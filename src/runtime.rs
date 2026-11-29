//! Shared plugin state: connection pool, per-context bindings and UI updates.
//!
//! Actions are thin handlers that delegate here. The state implements
//! [`PluginService`] so it receives the plugin-wide [`CommandSender`] at startup
//! and can drive feedback (tally lights, dial values, property-inspector status)
//! for every context from the connection pool's event stream.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use roland_rs::devices::v14k::{SessionConfig, V14kState};
use roland_rs::AsyncV14kClient;
use serde_json::{json, Value};
use streamdeck_plugin::{
    async_trait, ActionContext, CommandSender, PluginService, Result, Target, TriggerDescription,
};
use tokio::sync::{mpsc, oneshot};

use crate::actions::{build_job, Gesture, Job, CUSTOM, SELECT_PGM, SELECT_PST};
use crate::dial::{self, DialOutcome, DialState};
use crate::pool::{Pool, PoolEvent};
use crate::render::{accent_image, key_accent};
use crate::settings::{ActionSettings, EndpointInfo, EndpointKey, PiMessage, PiOut};

/// Built-in Stream Deck + layout with a title and a value line.
pub const DIAL_LAYOUT: &str = "$B1";

/// State shared by every action instance.
#[derive(Clone)]
pub struct AppState {
    runtime: Arc<Runtime>,
}

struct Runtime {
    pool: Pool,
    sender: Mutex<Option<CommandSender>>,
    events: Mutex<Option<mpsc::UnboundedReceiver<PoolEvent>>>,
    watches: Mutex<HashMap<String, Watch>>,
    dials: Mutex<HashMap<String, DialState>>,
    last_image: Mutex<HashMap<String, Option<String>>>,
}

#[derive(Clone)]
struct Watch {
    action: String,
    endpoint: Option<EndpointKey>,
    settings: ActionSettings,
    encoder: bool,
}

impl AppState {
    /// Create the shared state and the pool event channel.
    #[must_use]
    pub fn new() -> Self {
        let (events_tx, events_rx) = mpsc::unbounded_channel();
        Self {
            runtime: Arc::new(Runtime {
                pool: Pool::new(events_tx),
                sender: Mutex::new(None),
                events: Mutex::new(Some(events_rx)),
                watches: Mutex::new(HashMap::new()),
                dials: Mutex::new(HashMap::new()),
                last_image: Mutex::new(HashMap::new()),
            }),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl PluginService for AppState {
    async fn start(&self, sender: CommandSender) -> Result<()> {
        if let Ok(mut guard) = self.runtime.sender.lock() {
            *guard = Some(sender);
        }
        let events = self
            .runtime
            .events
            .lock()
            .ok()
            .and_then(|mut guard| guard.take());
        if let Some(mut events) = events {
            let runtime = Arc::clone(&self.runtime);
            tokio::spawn(async move {
                while let Some(event) = events.recv().await {
                    runtime.on_pool_event(event);
                }
            });
        }
        Ok(())
    }
}

impl AppState {
    /// Register a keypad/encoder instance and return its endpoint.
    pub async fn appear(
        &self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
        action: &str,
        encoder: bool,
    ) -> Result<()> {
        self.bind(ctx, action, encoder);
        if encoder {
            let _ = ctx.set_feedback_layout(DIAL_LAYOUT);
            let (rotate, push, touch) = trigger_labels(action);
            let _ = ctx.set_trigger_description(TriggerDescription {
                rotate: Some(rotate),
                push: Some(push),
                touch: Some(touch),
                long_touch: None,
            });
        }
        self.runtime.refresh(&ctx.identity().context);
        Ok(())
    }

    /// Re-register after a settings change (also covers `didReceiveSettings`).
    pub async fn settings_changed(
        &self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
        action: &str,
        encoder: bool,
    ) -> Result<()> {
        self.appear(ctx, action, encoder).await
    }

    /// Forget an instance and release its endpoint reference.
    pub fn disappear(&self, ctx: &ActionContext<'_, ActionSettings, AppState>) {
        let context = ctx.identity().context.clone();
        let previous = self
            .runtime
            .watches
            .lock()
            .ok()
            .and_then(|mut watches| watches.remove(&context));
        if let Some(watch) = previous {
            if let Some(endpoint) = &watch.endpoint {
                self.runtime.pool.unpin(endpoint);
            }
        }
        if let Ok(mut dials) = self.runtime.dials.lock() {
            dials.remove(&context);
        }
        if let Ok(mut images) = self.runtime.last_image.lock() {
            images.remove(&context);
        }
    }

    /// Handle `keyDown` / `keyUp`.
    pub async fn key_gesture(
        &self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
        action: &str,
        gesture: Gesture,
    ) -> Result<()> {
        let settings = ctx.settings();
        let job = match build_job(action, &settings, gesture) {
            Ok(Some(job)) => job,
            Ok(None) => return Ok(()),
            Err(message) => {
                let _ = ctx.log_message(&message);
                if gesture == Gesture::Down {
                    let _ = ctx.show_alert();
                }
                return Ok(());
            }
        };
        let Some(endpoint) = settings.endpoint() else {
            if gesture == Gesture::Down {
                let _ = ctx.show_alert();
            }
            return Ok(());
        };
        let (reply_tx, reply_rx) = oneshot::channel();
        if !self.runtime.pool.exec(&endpoint, job, reply_tx) {
            if gesture == Gesture::Down {
                let _ = ctx.show_alert();
            }
            return Ok(());
        }
        let sender = ctx.sender().clone();
        let context = ctx.identity().context.clone();
        let show_ok = gesture == Gesture::Down
            && action != SELECT_PGM
            && action != SELECT_PST
            && action != CUSTOM;
        tokio::spawn(async move {
            match reply_rx.await {
                Ok(Ok(())) => {
                    if show_ok {
                        let _ = sender.show_ok(&context);
                    }
                }
                Ok(Err(message)) => {
                    let _ = sender.log_message(&message);
                    let _ = sender.show_alert(&context);
                }
                Err(_) => {
                    let _ = sender.show_alert(&context);
                }
            }
        });
        Ok(())
    }

    /// Handle `dialRotate`.
    pub async fn dial_rotate(
        &self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
        action: &str,
        ticks: i32,
        pressed: bool,
    ) -> Result<()> {
        let Some(endpoint) = self.bind(ctx, action, true) else {
            return Ok(());
        };
        let context = ctx.identity().context.clone();
        let settings = ctx.settings();
        let state = self.runtime.device_state(&endpoint);
        let mut dial_state = self
            .runtime
            .dials
            .lock()
            .ok()
            .and_then(|dials| dials.get(&context).cloned())
            .unwrap_or_default();
        let outcome = dial::rotate(
            action,
            &settings,
            &state,
            &mut dial_state,
            i64::from(ticks),
            pressed,
        );
        if let Ok(mut dials) = self.runtime.dials.lock() {
            dials.insert(context.clone(), dial_state);
        }
        self.runtime.dispatch(&endpoint, outcome);
        self.runtime.refresh(&context);
        Ok(())
    }

    /// Handle `dialDown`.
    pub async fn dial_press(
        &self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
        action: &str,
    ) -> Result<()> {
        let Some(endpoint) = self.bind(ctx, action, true) else {
            return Ok(());
        };
        let context = ctx.identity().context.clone();
        let settings = ctx.settings();
        let state = self.runtime.device_state(&endpoint);
        let mut dial_state = self
            .runtime
            .dials
            .lock()
            .ok()
            .and_then(|dials| dials.get(&context).cloned())
            .unwrap_or_default();
        let outcome = dial::press(action, &settings, &state, &mut dial_state);
        if let Ok(mut dials) = self.runtime.dials.lock() {
            dials.insert(context.clone(), dial_state);
        }
        self.runtime.dispatch(&endpoint, outcome);
        self.runtime.refresh(&context);
        Ok(())
    }

    /// Handle `touchTap`.
    pub async fn dial_touch(
        &self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
        action: &str,
    ) -> Result<()> {
        let Some(endpoint) = self.bind(ctx, action, true) else {
            return Ok(());
        };
        let context = ctx.identity().context.clone();
        let settings = ctx.settings();
        let state = self.runtime.device_state(&endpoint);
        let mut dial_state = self
            .runtime
            .dials
            .lock()
            .ok()
            .and_then(|dials| dials.get(&context).cloned())
            .unwrap_or_default();
        let outcome = dial::touch(action, &settings, &state, &mut dial_state);
        if let Ok(mut dials) = self.runtime.dials.lock() {
            dials.insert(context.clone(), dial_state);
        }
        self.runtime.dispatch(&endpoint, outcome);
        self.runtime.refresh(&context);
        Ok(())
    }

    /// Send the current connection status to the property inspector.
    pub fn pi_appear(&self, ctx: &ActionContext<'_, ActionSettings, AppState>) -> Result<()> {
        self.runtime.push_status(&ctx.identity().context);
        Ok(())
    }

    /// Handle `sendToPlugin`.
    pub async fn pi_message(
        &self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
        payload: &Value,
    ) -> Result<()> {
        let message: PiMessage = serde_json::from_value(payload.clone()).unwrap_or_default();
        let context = ctx.identity().context.clone();
        if message.property_inspector.as_deref() == Some("propertyInspectorConnected") {
            self.runtime.push_status(&context);
            return Ok(());
        }
        if message.command.as_deref() != Some("test_connection") {
            return Ok(());
        }

        let host = message.host.unwrap_or_default().trim().to_string();
        let port = message.port.unwrap_or(8023);
        let password = message.password.unwrap_or_default();
        let sender = ctx.sender().clone();
        if host.is_empty() {
            if let Ok(value) = serde_json::to_value(PiOut::status("Enter a host")) {
                let _ = sender.send_to_property_inspector(&context, &value);
            }
            return Ok(());
        }
        if let Ok(value) = serde_json::to_value(PiOut::status("Testing…")) {
            let _ = sender.send_to_property_inspector(&context, &value);
        }
        tokio::spawn(async move {
            let payload = match probe(&host, port, &password).await {
                Ok((model, version)) => PiOut::status(format!("Connected ({model} {version})"))
                    .with_device(Some(model), Some(version)),
                Err(message) => PiOut::status(format!("Failed ({message})")),
            };
            if let Ok(value) = serde_json::to_value(payload) {
                let _ = sender.send_to_property_inspector(&context, &value);
            }
        });
        Ok(())
    }

    fn bind(
        &self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
        action: &str,
        encoder: bool,
    ) -> Option<EndpointKey> {
        let context = ctx.identity().context.clone();
        let settings = ctx.settings();
        let endpoint = settings.endpoint();
        let previous = {
            let mut watches = self.runtime.watches.lock().unwrap();
            let previous = watches.get(&context).cloned();
            watches.insert(
                context.clone(),
                Watch {
                    action: action.to_string(),
                    endpoint: endpoint.clone(),
                    settings,
                    encoder,
                },
            );
            previous
        };
        match (&previous, &endpoint) {
            (Some(prev), Some(new)) if prev.endpoint.as_ref() != Some(new) => {
                if let Some(old) = &prev.endpoint {
                    self.runtime.pool.unpin(old);
                }
                self.runtime.pool.ensure(new.clone());
                self.runtime.pool.pin(new);
            }
            (None, Some(new)) => {
                self.runtime.pool.ensure(new.clone());
                self.runtime.pool.pin(new);
            }
            (Some(prev), None) => {
                if let Some(old) = &prev.endpoint {
                    self.runtime.pool.unpin(old);
                }
            }
            _ => {}
        }
        endpoint
    }
}

impl Runtime {
    fn sender(&self) -> Option<CommandSender> {
        self.sender.lock().ok().and_then(|guard| guard.clone())
    }

    fn device_state(&self, key: &EndpointKey) -> V14kState {
        match self.pool.state(key) {
            Some(state) => state.lock().map(|guard| guard.clone()).unwrap_or_default(),
            None => V14kState::default(),
        }
    }

    fn on_pool_event(&self, event: PoolEvent) {
        match event {
            PoolEvent::Status(key, status) => {
                self.pool.set_status(key.clone(), status.clone());
                let label = status.label();
                self.for_each_context(&key, |context| {
                    self.push_status_value(context, label.clone());
                });
                self.refresh_endpoint(&key);
            }
            PoolEvent::State(key) | PoolEvent::Tally(key) => self.refresh_endpoint(&key),
            PoolEvent::Log(message) => {
                if let Some(sender) = self.sender() {
                    let _ = sender.log_message(&message);
                }
            }
        }
    }

    fn for_each_context(&self, key: &EndpointKey, mut f: impl FnMut(&str)) {
        let contexts: Vec<String> = self
            .watches
            .lock()
            .map(|watches| {
                watches
                    .iter()
                    .filter(|(_, watch)| watch.endpoint.as_ref() == Some(key))
                    .map(|(context, _)| context.clone())
                    .collect()
            })
            .unwrap_or_default();
        for context in contexts {
            f(&context);
        }
    }

    fn refresh_endpoint(&self, key: &EndpointKey) {
        self.for_each_context(key, |context| self.refresh(context));
    }

    fn refresh(&self, context: &str) {
        let Some(sender) = self.sender() else {
            return;
        };
        let Some(watch) = self
            .watches
            .lock()
            .ok()
            .and_then(|watches| watches.get(context).cloned())
        else {
            return;
        };
        let state = watch
            .endpoint
            .as_ref()
            .map(|key| self.device_state(key))
            .unwrap_or_default();

        if watch.encoder {
            let dial_state = self
                .dials
                .lock()
                .ok()
                .and_then(|dials| dials.get(context).cloned())
                .unwrap_or_default();
            let (title, value) =
                dial::feedback(&watch.action, &watch.settings, &state, &dial_state);
            let payload = json!({ "title": title, "value": value });
            let _ = sender.set_feedback(context, &payload);
            return;
        }

        let accent = key_accent(&watch.action, &watch.settings, &state);
        let image = accent.map(accent_image);
        let changed = self
            .last_image
            .lock()
            .map(|mut last| {
                if last.get(context) == Some(&image) {
                    false
                } else {
                    last.insert(context.to_string(), image.clone());
                    true
                }
            })
            .unwrap_or(false);
        if changed {
            let _ = sender.set_image(context, image.as_deref(), Target::HardwareAndSoftware, None);
        }
    }

    fn push_status_value(&self, context: &str, label: String) {
        let Some(sender) = self.sender() else {
            return;
        };
        let endpoints = self
            .pool
            .endpoints()
            .into_iter()
            .map(|(key, status)| EndpointInfo {
                host: key.host,
                port: key.port,
                status: status.label(),
            })
            .collect();
        let payload = PiOut::status(label).with_endpoints(endpoints);
        if let Ok(value) = serde_json::to_value(payload) {
            let _ = sender.send_to_property_inspector(context, &value);
        }
    }

    fn push_status(&self, context: &str) {
        let label = match self.watches.lock().ok().and_then(|watches| {
            watches
                .get(context)
                .and_then(|watch| watch.endpoint.clone())
        }) {
            Some(key) => self
                .pool
                .status(&key)
                .map(|status| status.label())
                .unwrap_or_else(|| "Not connected".to_string()),
            None => "Enter a host".to_string(),
        };
        self.push_status_value(context, label);
    }

    fn dispatch(&self, endpoint: &EndpointKey, outcome: DialOutcome) {
        let DialOutcome::Command(command) = outcome else {
            return;
        };
        let job = Job {
            commands: vec![command],
            settle_ms: 0,
        };
        let (reply_tx, reply_rx) = oneshot::channel();
        if !self.pool.exec(endpoint, job, reply_tx) {
            if let Some(sender) = self.sender() {
                let _ = sender.log_message("not connected");
            }
            return;
        }
        let sender = self.sender();
        tokio::spawn(async move {
            if let Ok(Err(message)) = reply_rx.await {
                if let Some(sender) = sender {
                    let _ = sender.log_message(&message);
                }
            }
        });
    }
}

fn trigger_labels(action: &str) -> (String, String, String) {
    use crate::actions::{
        DIAL_AUDIO_LEVEL, DIAL_CAMERA, DIAL_DSK, DIAL_FADER, DIAL_PINP_POSITION, DIAL_ROI_POSITION,
        DIAL_ROI_ZOOM, DIAL_SPLIT_POSITION, DIAL_TRANSITION_TIME,
    };
    match action {
        DIAL_FADER => ("Fade".to_string(), "CUT".to_string(), "AUTO".to_string()),
        DIAL_TRANSITION_TIME => (
            "Adjust".to_string(),
            "AUTO".to_string(),
            "Target".to_string(),
        ),
        DIAL_DSK => (
            "Level".to_string(),
            "DSK".to_string(),
            "Lvl/Gain".to_string(),
        ),
        DIAL_PINP_POSITION => ("Move".to_string(), "PinP".to_string(), "H/V".to_string()),
        DIAL_SPLIT_POSITION => (
            "Move".to_string(),
            "SPLIT".to_string(),
            "PGM/PST".to_string(),
        ),
        DIAL_ROI_ZOOM => (
            "Zoom".to_string(),
            "ROI".to_string(),
            "ROI slot".to_string(),
        ),
        DIAL_ROI_POSITION => ("Move".to_string(), "ROI".to_string(), "H/V".to_string()),
        DIAL_AUDIO_LEVEL => ("Level".to_string(), "Mute".to_string(), "Solo".to_string()),
        DIAL_CAMERA => ("Speed".to_string(), "AF".to_string(), "Reset".to_string()),
        _ => (
            "Adjust".to_string(),
            "Press".to_string(),
            "Touch".to_string(),
        ),
    }
}

async fn probe(
    host: &str,
    port: u16,
    password: &str,
) -> std::result::Result<(String, String), String> {
    let config = SessionConfig {
        password: password.to_string(),
        poll_enabled: false,
        tally_auto_send: false,
        fetch_memory_names: false,
        ..SessionConfig::default()
    };
    let mut client = AsyncV14kClient::connect_on_port(host, port, config)
        .await
        .map_err(|err| err.to_string())?;
    client
        .login(Duration::from_secs(6))
        .await
        .map_err(|err| err.to_string())?;
    client.ver().await.map_err(|err| err.to_string())
}
