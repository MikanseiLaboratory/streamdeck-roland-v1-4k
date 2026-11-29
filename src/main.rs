//! Roland V-1-4K Stream Deck plugin (native, Rust).
//!
//! Keys mirror the switcher's own cross-point / transition controls; the Stream
//! Deck + dials edit continuous parameters (fader, transition time, DSK, PinP /
//! SPLIT / ROI positions, audio levels, camera speed) and the touch strip
//! changes what the dial edits.

mod actions;
mod dial;
mod pool;
mod render;
mod settings;

use std::collections::HashMap;
use std::env;
use std::time::Duration;

use futures::{SinkExt, StreamExt};
use roland_rs::devices::v14k::{SessionConfig, V14kState};
use roland_rs::AsyncV14kClient;
use serde_json::{json, Value};
use streamdeck_rs::registration::RegistrationParams;
use streamdeck_rs::{
    ImagePayload, LogMessagePayload, Message, MessageOut, SetFeedbackLayoutPayload,
    SetTriggerDescriptionPayload, StreamDeckSocket, Target,
};
use tokio::sync::{mpsc, oneshot};

use actions::{build_job, is_encoder_action, Gesture, Job, SELECT_PGM, SELECT_PST};
use dial::{DialOutcome, DialState};
use pool::{Pool, PoolEvent};
use render::{accent_image, key_accent};
use settings::{ActionSettings, EndpointInfo, EndpointKey, PiMessage, PiOut};

type SdSocket = StreamDeckSocket<(), ActionSettings, PiMessage, PiOut>;

/// Built-in Stream Deck + layout with a title and a value line.
const DIAL_LAYOUT: &str = "$B1";

enum Outgoing {
    SetImage {
        context: String,
        image: Option<String>,
    },
    SetFeedback {
        context: String,
        payload: Value,
    },
    SetLayout {
        context: String,
        layout: String,
    },
    TriggerDescription {
        context: String,
        rotate: String,
        push: String,
        touch: String,
    },
    ShowOk {
        context: String,
    },
    ShowAlert {
        context: String,
    },
    ToPi {
        action: String,
        context: String,
        payload: PiOut,
    },
    GetSettings {
        context: String,
    },
    Log {
        message: String,
    },
}

struct Watch {
    action: String,
    endpoint: Option<EndpointKey>,
    settings: ActionSettings,
    encoder: bool,
}

struct Plugin {
    pool: Pool,
    outgoing: mpsc::UnboundedSender<Outgoing>,
    open_pi: HashMap<String, String>,
    watches: HashMap<String, Watch>,
    dials: HashMap<String, DialState>,
    last_image: HashMap<String, Option<String>>,
}

#[tokio::main]
async fn main() {
    let params = RegistrationParams::from_args(env::args()).expect("Stream Deck registration args");
    let mut socket: SdSocket = StreamDeckSocket::connect(params.port, params.event, params.uuid)
        .await
        .expect("connect to Stream Deck");

    let (outgoing_tx, mut outgoing_rx) = mpsc::unbounded_channel();
    let (pool_tx, mut pool_rx) = mpsc::unbounded_channel();
    let mut plugin = Plugin {
        pool: Pool::new(pool_tx),
        outgoing: outgoing_tx,
        open_pi: HashMap::new(),
        watches: HashMap::new(),
        dials: HashMap::new(),
        last_image: HashMap::new(),
    };

    loop {
        tokio::select! {
            message = socket.next() => {
                match message {
                    Some(Ok(message)) => plugin.handle(message),
                    Some(Err(err)) => eprintln!("streamdeck read error: {err:?}"),
                    None => break,
                }
            }
            out = outgoing_rx.recv() => {
                let Some(out) = out else { break };
                if let Err(err) = send_out(&mut socket, out).await {
                    eprintln!("streamdeck write error: {err}");
                }
            }
            event = pool_rx.recv() => {
                let Some(event) = event else { break };
                plugin.on_pool_event(event);
            }
        }
    }
}

async fn send_out(socket: &mut SdSocket, out: Outgoing) -> Result<(), String> {
    let result = match out {
        Outgoing::SetImage { context, image } => {
            socket
                .send(MessageOut::SetImage {
                    context,
                    payload: ImagePayload {
                        image,
                        target: Target::Both,
                        state: None,
                    },
                })
                .await
        }
        Outgoing::SetFeedback { context, payload } => {
            socket
                .send(MessageOut::SetFeedback { context, payload })
                .await
        }
        Outgoing::SetLayout { context, layout } => {
            socket
                .send(MessageOut::SetFeedbackLayout {
                    context,
                    payload: SetFeedbackLayoutPayload { layout },
                })
                .await
        }
        Outgoing::TriggerDescription {
            context,
            rotate,
            push,
            touch,
        } => {
            socket
                .send(MessageOut::SetTriggerDescription {
                    context,
                    payload: SetTriggerDescriptionPayload {
                        long_touch: None,
                        push: Some(push),
                        rotate: Some(rotate),
                        touch: Some(touch),
                    },
                })
                .await
        }
        Outgoing::ShowOk { context } => socket.send(MessageOut::ShowOk { context }).await,
        Outgoing::ShowAlert { context } => socket.send(MessageOut::ShowAlert { context }).await,
        Outgoing::ToPi {
            action,
            context,
            payload,
        } => {
            socket
                .send(MessageOut::SendToPropertyInspector {
                    action,
                    context,
                    payload,
                })
                .await
        }
        Outgoing::GetSettings { context } => socket.send(MessageOut::GetSettings { context }).await,
        Outgoing::Log { message } => {
            socket
                .send(MessageOut::LogMessage {
                    payload: LogMessagePayload { message },
                })
                .await
        }
    };
    result.map_err(|err| format!("{err:?}"))
}

impl Plugin {
    fn handle(&mut self, message: Message<(), ActionSettings, PiMessage>) {
        match message {
            Message::WillAppear {
                action,
                context,
                payload,
                ..
            } => self.on_appear(action, context, payload.settings),
            Message::DidReceiveSettings {
                action,
                context,
                payload,
                ..
            } => {
                self.on_appear(action, context.clone(), payload.settings);
                self.push_status(&context);
            }
            Message::WillDisappear { context, .. } => self.on_disappear(&context),
            Message::KeyDown {
                action,
                context,
                payload,
                ..
            } => self.run_key(action, context, payload.settings, Gesture::Down),
            Message::KeyUp {
                action,
                context,
                payload,
                ..
            } => self.run_key(action, context, payload.settings, Gesture::Up),
            Message::DialDown {
                action,
                context,
                payload,
                ..
            } => self.run_dial_press(action, context, payload.settings),
            Message::DialRotate {
                action,
                context,
                payload,
                ..
            } => self.run_dial_rotate(
                action,
                context,
                payload.settings,
                payload.ticks,
                payload.pressed,
            ),
            Message::TouchTap {
                action,
                context,
                payload,
                ..
            } => {
                let _ = action;
                self.run_dial_touch(context, payload.settings);
            }
            Message::DialUp { .. } => {}
            Message::PropertyInspectorDidAppear {
                action, context, ..
            } => {
                self.open_pi.insert(context.clone(), action);
                if !self.watches.contains_key(&context) {
                    let _ = self.outgoing.send(Outgoing::GetSettings {
                        context: context.clone(),
                    });
                }
                self.push_status(&context);
            }
            Message::PropertyInspectorDidDisappear { context, .. } => {
                self.open_pi.remove(&context);
            }
            Message::SendToPlugin {
                action,
                context,
                payload,
            } => self.on_pi_message(action, context, payload),
            _ => {}
        }
    }

    fn on_appear(&mut self, action: String, context: String, settings: ActionSettings) {
        let endpoint = settings.endpoint();
        let encoder = is_encoder_action(&action);

        if let Some(previous) = self.watches.get(&context) {
            let previous_endpoint = previous.endpoint.clone();
            if previous_endpoint != endpoint {
                if let Some(old) = &previous_endpoint {
                    self.pool.unpin(old);
                }
                if let Some(new) = &endpoint {
                    self.pool.ensure(new.clone());
                    self.pool.pin(new);
                }
            }
        } else if let Some(key) = &endpoint {
            self.pool.ensure(key.clone());
            self.pool.pin(key);
        }

        if encoder {
            let _ = self.outgoing.send(Outgoing::SetLayout {
                context: context.clone(),
                layout: DIAL_LAYOUT.to_string(),
            });
            let (rotate, push, touch) = trigger_labels(&action);
            let _ = self.outgoing.send(Outgoing::TriggerDescription {
                context: context.clone(),
                rotate,
                push,
                touch,
            });
        }

        self.watches.insert(
            context.clone(),
            Watch {
                action,
                endpoint,
                settings,
                encoder,
            },
        );
        self.refresh(&context);
    }

    fn on_disappear(&mut self, context: &str) {
        if let Some(watch) = self.watches.remove(context) {
            if let Some(key) = &watch.endpoint {
                self.pool.unpin(key);
            }
        }
        self.dials.remove(context);
        self.last_image.remove(context);
        let _ = self.outgoing.send(Outgoing::SetImage {
            context: context.to_string(),
            image: None,
        });
    }

    fn run_key(
        &mut self,
        action: String,
        context: String,
        settings: ActionSettings,
        gesture: Gesture,
    ) {
        let job = match build_job(&action, &settings, gesture) {
            Ok(Some(job)) => job,
            Ok(None) => return,
            Err(message) => {
                self.log(message);
                if gesture == Gesture::Down {
                    let _ = self.outgoing.send(Outgoing::ShowAlert {
                        context: context.clone(),
                    });
                }
                return;
            }
        };
        let Some(endpoint) = settings.endpoint() else {
            if gesture == Gesture::Down {
                let _ = self.outgoing.send(Outgoing::ShowAlert {
                    context: context.clone(),
                });
            }
            return;
        };
        let (reply_tx, reply_rx) = oneshot::channel();
        if !self.pool.exec(&endpoint, job, reply_tx) {
            if gesture == Gesture::Down {
                let _ = self.outgoing.send(Outgoing::ShowAlert { context });
            }
            return;
        }
        let outgoing = self.outgoing.clone();
        let show_feedback = gesture == Gesture::Down
            && action != SELECT_PGM
            && action != SELECT_PST
            && action != actions::CUSTOM;
        tokio::spawn(async move {
            match reply_rx.await {
                Ok(Ok(())) => {
                    if show_feedback {
                        let _ = outgoing.send(Outgoing::ShowOk { context });
                    }
                }
                Ok(Err(message)) => {
                    let _ = outgoing.send(Outgoing::Log { message });
                    let _ = outgoing.send(Outgoing::ShowAlert { context });
                }
                Err(_) => {
                    let _ = outgoing.send(Outgoing::ShowAlert { context });
                }
            }
        });
    }

    fn run_dial_rotate(
        &mut self,
        action: String,
        context: String,
        settings: ActionSettings,
        ticks: i64,
        pressed: bool,
    ) {
        let Some(endpoint) = settings.endpoint() else {
            return;
        };
        let newly_watched = !self.watches.contains_key(&context);
        self.watches.insert(
            context.clone(),
            Watch {
                action: action.clone(),
                endpoint: Some(endpoint.clone()),
                settings: settings.clone(),
                encoder: true,
            },
        );
        self.pool.ensure(endpoint.clone());
        if newly_watched {
            self.pool.pin(&endpoint);
        }
        let state = self.snapshot(&endpoint);
        let mut dial_state = self.dials.get(&context).cloned().unwrap_or_default();
        let outcome = dial::rotate(&action, &settings, &state, &mut dial_state, ticks, pressed);
        self.dials.insert(context.clone(), dial_state);
        self.dispatch(outcome, &endpoint, &context);
        self.refresh(&context);
    }

    fn run_dial_press(&mut self, action: String, context: String, settings: ActionSettings) {
        let Some(endpoint) = settings.endpoint() else {
            return;
        };
        let newly_watched = !self.watches.contains_key(&context);
        self.watches.insert(
            context.clone(),
            Watch {
                action: action.clone(),
                endpoint: Some(endpoint.clone()),
                settings: settings.clone(),
                encoder: true,
            },
        );
        self.pool.ensure(endpoint.clone());
        if newly_watched {
            self.pool.pin(&endpoint);
        }
        let state = self.snapshot(&endpoint);
        let mut dial_state = self.dials.get(&context).cloned().unwrap_or_default();
        let outcome = dial::press(&action, &settings, &state, &mut dial_state);
        self.dials.insert(context.clone(), dial_state);
        self.dispatch(outcome, &endpoint, &context);
        self.refresh(&context);
    }

    fn run_dial_touch(&mut self, context: String, settings: ActionSettings) {
        let Some(endpoint) = settings.endpoint() else {
            return;
        };
        let action = self
            .watches
            .get(&context)
            .map(|watch| watch.action.clone())
            .unwrap_or_default();
        if action.is_empty() {
            return;
        }
        let state = self.snapshot(&endpoint);
        let mut dial_state = self.dials.get(&context).cloned().unwrap_or_default();
        let outcome = dial::touch(&action, &settings, &state, &mut dial_state);
        self.dials.insert(context.clone(), dial_state);
        self.dispatch(outcome, &endpoint, &context);
        self.refresh(&context);
    }

    fn dispatch(&mut self, outcome: DialOutcome, endpoint: &EndpointKey, context: &str) {
        match outcome {
            DialOutcome::Command(command) => {
                let job = Job {
                    commands: vec![command],
                    settle_ms: 0,
                };
                let (reply_tx, reply_rx) = oneshot::channel();
                if !self.pool.exec(endpoint, job, reply_tx) {
                    let _ = self.outgoing.send(Outgoing::ShowAlert {
                        context: context.to_string(),
                    });
                    return;
                }
                let outgoing = self.outgoing.clone();
                tokio::spawn(async move {
                    if let Ok(Err(message)) = reply_rx.await {
                        let _ = outgoing.send(Outgoing::Log { message });
                    }
                });
            }
            DialOutcome::Refresh => {}
            DialOutcome::None => {}
        }
    }

    fn snapshot(&self, endpoint: &EndpointKey) -> V14kState {
        match self.pool.state(endpoint) {
            Some(state) => state.lock().map(|guard| guard.clone()).unwrap_or_default(),
            None => V14kState::default(),
        }
    }

    fn refresh(&mut self, context: &str) {
        let Some(watch) = self.watches.get(context) else {
            return;
        };
        let endpoint = watch.endpoint.clone();
        let state = endpoint
            .as_ref()
            .map(|key| self.snapshot(key))
            .unwrap_or_default();

        if watch.encoder {
            let dial_state = self.dials.get(context).cloned().unwrap_or_default();
            let (title, value) =
                dial::feedback(&watch.action, &watch.settings, &state, &dial_state);
            let _ = self.outgoing.send(Outgoing::SetFeedback {
                context: context.to_string(),
                payload: json!({ "title": title, "value": value }),
            });
            return;
        }

        let accent = key_accent(&watch.action, &watch.settings, &state);
        let image = accent.map(accent_image);
        if self.last_image.get(context) == Some(&image) {
            return;
        }
        self.last_image.insert(context.to_string(), image.clone());
        let _ = self.outgoing.send(Outgoing::SetImage {
            context: context.to_string(),
            image,
        });
    }

    fn refresh_endpoint(&mut self, endpoint: &EndpointKey) {
        let contexts: Vec<String> = self
            .watches
            .iter()
            .filter(|(_, watch)| watch.endpoint.as_ref() == Some(endpoint))
            .map(|(context, _)| context.clone())
            .collect();
        for context in contexts {
            self.refresh(&context);
        }
    }

    fn on_pool_event(&mut self, event: PoolEvent) {
        match event {
            PoolEvent::Status(key, status) => {
                self.pool.set_status(key.clone(), status.clone());
                self.push_status_endpoint(&key, status.label());
                self.refresh_endpoint(&key);
            }
            PoolEvent::State(key) | PoolEvent::Tally(key) => {
                self.refresh_endpoint(&key);
            }
            PoolEvent::Log(message) => self.log(message),
        }
    }

    fn on_pi_message(&mut self, action: String, context: String, payload: PiMessage) {
        if payload.property_inspector.as_deref() == Some("propertyInspectorConnected") {
            self.open_pi.insert(context.clone(), action);
            self.push_status(&context);
            return;
        }
        if payload.command.as_deref() == Some("test_connection") {
            let host = payload.host.unwrap_or_default().trim().to_string();
            let port = payload.port.unwrap_or(8023);
            let password = payload.password.unwrap_or_default();
            if host.is_empty() {
                let _ = self.outgoing.send(Outgoing::ToPi {
                    action,
                    context,
                    payload: PiOut::status("Enter a host"),
                });
                return;
            }
            let _ = self.outgoing.send(Outgoing::ToPi {
                action: action.clone(),
                context: context.clone(),
                payload: PiOut::status("Testing…"),
            });
            let outgoing = self.outgoing.clone();
            tokio::spawn(async move {
                let payload = match probe(&host, port, &password).await {
                    Ok((model, version)) => PiOut::status(format!("Connected ({model} {version})"))
                        .with_device(Some(model), Some(version)),
                    Err(message) => PiOut::status(format!("Failed ({message})")),
                };
                let _ = outgoing.send(Outgoing::ToPi {
                    action,
                    context,
                    payload,
                });
            });
        }
    }

    fn push_status(&self, context: &str) {
        let Some(watch) = self.watches.get(context) else {
            return;
        };
        let label = match &watch.endpoint {
            Some(key) => self
                .pool
                .status(key)
                .map(|status| status.label())
                .unwrap_or_else(|| "Not connected".to_string()),
            None => "Enter a host".to_string(),
        };
        self.push_status_value(context, label);
    }

    fn push_status_endpoint(&self, endpoint: &EndpointKey, label: String) {
        let contexts: Vec<String> = self
            .watches
            .iter()
            .filter(|(_, watch)| watch.endpoint.as_ref() == Some(endpoint))
            .map(|(context, _)| context.clone())
            .collect();
        for context in contexts {
            self.push_status_value(&context, label.clone());
        }
    }

    fn push_status_value(&self, context: &str, label: String) {
        let Some(action) = self.open_pi.get(context) else {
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
        let _ = self.outgoing.send(Outgoing::ToPi {
            action: action.clone(),
            context: context.to_string(),
            payload: PiOut::status(label).with_endpoints(endpoints),
        });
    }

    fn log(&self, message: impl Into<String>) {
        let _ = self.outgoing.send(Outgoing::Log {
            message: message.into(),
        });
    }
}

fn trigger_labels(action: &str) -> (String, String, String) {
    match action {
        actions::DIAL_FADER => ("Fade".to_string(), "CUT".to_string(), "AUTO".to_string()),
        actions::DIAL_TRANSITION_TIME => (
            "Adjust".to_string(),
            "AUTO".to_string(),
            "Target".to_string(),
        ),
        actions::DIAL_DSK => (
            "Level".to_string(),
            "DSK".to_string(),
            "Lvl/Gain".to_string(),
        ),
        actions::DIAL_PINP_POSITION => ("Move".to_string(), "PinP".to_string(), "H/V".to_string()),
        actions::DIAL_SPLIT_POSITION => (
            "Move".to_string(),
            "SPLIT".to_string(),
            "PGM/PST".to_string(),
        ),
        actions::DIAL_ROI_ZOOM => (
            "Zoom".to_string(),
            "ROI".to_string(),
            "ROI slot".to_string(),
        ),
        actions::DIAL_ROI_POSITION => ("Move".to_string(), "ROI".to_string(), "H/V".to_string()),
        actions::DIAL_AUDIO_LEVEL => ("Level".to_string(), "Mute".to_string(), "Solo".to_string()),
        actions::DIAL_CAMERA => ("Speed".to_string(), "AF".to_string(), "Reset".to_string()),
        _ => (
            "Adjust".to_string(),
            "Press".to_string(),
            "Touch".to_string(),
        ),
    }
}

async fn probe(host: &str, port: u16, password: &str) -> Result<(String, String), String> {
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
