//! Per-endpoint connection tasks.
//!
//! Each `(host, port, password)` gets one TCP connection owned by a task. The
//! task logs in, drives the poll plan, executes queued key/dial commands and
//! republishes status, tally and state changes to the plugin.
//!
//! The pool itself is cloneable and uses interior mutability so it can live in
//! the Stream Deck plugin state shared by every action.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use roland_rs::devices::v14k::{Event, SessionConfig, V14kState};
use roland_rs::{AsyncV14kClient, V14kError};
use tokio::sync::{mpsc, oneshot};

use crate::actions::Job;
use crate::settings::EndpointKey;

const IDLE_LIMIT: Duration = Duration::from_secs(30);
const MAX_BACKOFF_SECS: u64 = 30;
const LOGIN_TIMEOUT: Duration = Duration::from_secs(6);
const COMMAND_TIMEOUT: Duration = Duration::from_secs(3);
const TICK: Duration = Duration::from_millis(50);

/// Work items for an endpoint task.
pub enum Work {
    Exec {
        job: Job,
        reply: oneshot::Sender<Result<(), String>>,
    },
    Pin,
    Unpin,
}

/// Connection state shown in the property inspector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionStatus {
    Connecting,
    Connected,
    Retrying { backoff_secs: u64, error: String },
    AuthFailed(String),
    Disconnected,
}

impl ConnectionStatus {
    pub fn label(&self) -> String {
        match self {
            Self::Connecting => "Connecting…".to_string(),
            Self::Connected => "Connected".to_string(),
            Self::Retrying {
                backoff_secs,
                error,
            } => format!("Retrying in {backoff_secs}s ({error})"),
            Self::AuthFailed(reason) => format!("Authentication failed ({reason})"),
            Self::Disconnected => "Disconnected".to_string(),
        }
    }
}

/// Events published to the plugin.
#[derive(Debug, Clone)]
pub enum PoolEvent {
    Status(EndpointKey, ConnectionStatus),
    State(EndpointKey),
    Tally(EndpointKey),
    Log(String),
}

struct Slot {
    tx: mpsc::UnboundedSender<Work>,
    state: Arc<Mutex<V14kState>>,
    status: ConnectionStatus,
    refs: usize,
}

struct Inner {
    events: mpsc::UnboundedSender<PoolEvent>,
    slots: Mutex<HashMap<EndpointKey, Slot>>,
}

/// Cloneable connection pool keyed by [`EndpointKey`].
#[derive(Clone)]
pub struct Pool {
    inner: Arc<Inner>,
}

impl Pool {
    pub fn new(events: mpsc::UnboundedSender<PoolEvent>) -> Self {
        Self {
            inner: Arc::new(Inner {
                events,
                slots: Mutex::new(HashMap::new()),
            }),
        }
    }

    /// Make sure an endpoint task exists and return its shared state.
    pub fn ensure(&self, key: EndpointKey) -> Arc<Mutex<V14kState>> {
        {
            let slots = self.inner.slots.lock().unwrap();
            if let Some(slot) = slots.get(&key) {
                if !slot.tx.is_closed() {
                    return slot.state.clone();
                }
            }
        }

        let (tx, rx) = mpsc::unbounded_channel();
        let state = Arc::new(Mutex::new(V14kState::default()));
        {
            let mut slots = self.inner.slots.lock().unwrap();
            // Re-check after releasing the lock above.
            if let Some(slot) = slots.get(&key) {
                if !slot.tx.is_closed() {
                    return slot.state.clone();
                }
            }
            slots.insert(
                key.clone(),
                Slot {
                    tx: tx.clone(),
                    state: state.clone(),
                    status: ConnectionStatus::Connecting,
                    refs: 0,
                },
            );
        }
        tokio::spawn(run_endpoint(
            key,
            rx,
            self.inner.events.clone(),
            state.clone(),
        ));
        state
    }

    /// Mark that an action now depends on this endpoint.
    pub fn pin(&self, key: &EndpointKey) {
        let mut slots = self.inner.slots.lock().unwrap();
        if let Some(slot) = slots.get_mut(key) {
            slot.refs = slot.refs.saturating_add(1);
            let _ = slot.tx.send(Work::Pin);
        }
    }

    /// Mark that an action no longer depends on this endpoint.
    pub fn unpin(&self, key: &EndpointKey) {
        let mut slots = self.inner.slots.lock().unwrap();
        if let Some(slot) = slots.get_mut(key) {
            slot.refs = slot.refs.saturating_sub(1);
            let _ = slot.tx.send(Work::Unpin);
        }
    }

    /// Queue a job for the endpoint task.
    pub fn exec(
        &self,
        key: &EndpointKey,
        job: Job,
        reply: oneshot::Sender<Result<(), String>>,
    ) -> bool {
        let slots = self.inner.slots.lock().unwrap();
        match slots.get(key) {
            Some(slot) => slot.tx.send(Work::Exec { job, reply }).is_ok(),
            None => false,
        }
    }

    /// Shared state for a connected endpoint.
    pub fn state(&self, key: &EndpointKey) -> Option<Arc<Mutex<V14kState>>> {
        let slots = self.inner.slots.lock().unwrap();
        slots.get(key).map(|slot| slot.state.clone())
    }

    /// Last known status.
    pub fn status(&self, key: &EndpointKey) -> Option<ConnectionStatus> {
        let slots = self.inner.slots.lock().unwrap();
        slots.get(key).map(|slot| slot.status.clone())
    }

    /// Record a status published by an endpoint task.
    pub fn set_status(&self, key: EndpointKey, status: ConnectionStatus) {
        let mut slots = self.inner.slots.lock().unwrap();
        if let Some(slot) = slots.get_mut(&key) {
            slot.status = status;
        }
    }

    /// Known endpoints for the property inspector.
    pub fn endpoints(&self) -> Vec<(EndpointKey, ConnectionStatus)> {
        let slots = self.inner.slots.lock().unwrap();
        let mut list: Vec<(EndpointKey, ConnectionStatus)> = slots
            .iter()
            .map(|(key, slot)| (key.clone(), slot.status.clone()))
            .collect();
        list.sort_by(|a, b| a.0.host.cmp(&b.0.host).then(a.0.port.cmp(&b.0.port)));
        list
    }
}

/// One endpoint task: connect, log in, poll, execute, reconnect.
async fn run_endpoint(
    key: EndpointKey,
    mut rx: mpsc::UnboundedReceiver<Work>,
    events: mpsc::UnboundedSender<PoolEvent>,
    state: Arc<Mutex<V14kState>>,
) {
    let mut backoff = 1u64;
    let mut refs: i32 = 0;

    loop {
        let _ = events.send(PoolEvent::Status(key.clone(), ConnectionStatus::Connecting));

        let config = SessionConfig {
            password: key.password.clone(),
            ..SessionConfig::default()
        };
        let mut client = match AsyncV14kClient::connect_on_port(&key.host, key.port, config).await {
            Ok(client) => client,
            Err(err) => {
                if !wait_backoff(&mut rx, &events, &key, &mut backoff, err.to_string()).await {
                    return;
                }
                continue;
            }
        };

        match client.login(LOGIN_TIMEOUT).await {
            Ok(()) => {}
            Err(V14kError::Authentication(reason)) => {
                let _ = events.send(PoolEvent::Status(
                    key.clone(),
                    ConnectionStatus::AuthFailed(reason.to_string()),
                ));
                // Do not retry: every rejected login makes the device wait longer.
                loop {
                    match rx.recv().await {
                        None => return,
                        Some(Work::Exec { reply, .. }) => {
                            let _ = reply.send(Err(format!("authentication failed: {reason}")));
                        }
                        Some(_) => {}
                    }
                }
            }
            Err(err) => {
                if !wait_backoff(&mut rx, &events, &key, &mut backoff, err.to_string()).await {
                    return;
                }
                continue;
            }
        }

        backoff = 1;
        *state.lock().unwrap() = client.state().clone();
        let _ = events.send(PoolEvent::Status(key.clone(), ConnectionStatus::Connected));
        let _ = events.send(PoolEvent::State(key.clone()));

        let mut ticker = tokio::time::interval(TICK);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut idle_since = Some(Instant::now());

        loop {
            tokio::select! {
                work = rx.recv() => {
                    let Some(work) = work else { return };
                    match work {
                        Work::Pin => {
                            refs += 1;
                            idle_since = None;
                        }
                        Work::Unpin => {
                            refs -= 1;
                            if refs <= 0 {
                                idle_since = Some(Instant::now());
                            }
                        }
                        Work::Exec { job, reply } => {
                            idle_since = None;
                            let result = execute_job(&mut client, job, &events, &key).await;
                            *state.lock().unwrap() = client.state().clone();
                            let _ = events.send(PoolEvent::State(key.clone()));
                            let _ = reply.send(result);
                        }
                    }
                }
                _ = ticker.tick() => {
                    let mut client_events = Vec::new();
                    match client.step(TICK, &mut client_events).await {
                        Ok(()) => {
                            let mut changed = false;
                            for event in client_events {
                                changed |= forward_event(event, &events, &key);
                            }
                            if changed {
                                *state.lock().unwrap() = client.state().clone();
                                let _ = events.send(PoolEvent::State(key.clone()));
                            }
                        }
                        Err(V14kError::Authentication(reason)) => {
                            let _ = events.send(PoolEvent::Status(
                                key.clone(),
                                ConnectionStatus::AuthFailed(reason.to_string()),
                            ));
                            break;
                        }
                        Err(err) => {
                            let _ = events.send(PoolEvent::Status(
                                key.clone(),
                                ConnectionStatus::Retrying {
                                    backoff_secs: backoff,
                                    error: err.to_string(),
                                },
                            ));
                            break;
                        }
                    }

                    if refs <= 0 {
                        if let Some(since) = idle_since {
                            if since.elapsed() >= IDLE_LIMIT {
                                let _ = events.send(PoolEvent::Status(
                                    key.clone(),
                                    ConnectionStatus::Disconnected,
                                ));
                                return;
                            }
                        }
                    }
                }
            }
        }

        if !wait_backoff(
            &mut rx,
            &events,
            &key,
            &mut backoff,
            "connection lost".to_string(),
        )
        .await
        {
            return;
        }
    }
}

async fn execute_job(
    client: &mut AsyncV14kClient,
    job: Job,
    events: &mpsc::UnboundedSender<PoolEvent>,
    key: &EndpointKey,
) -> Result<(), String> {
    for command in job.commands {
        let observed = client
            .execute(command, COMMAND_TIMEOUT)
            .await
            .map_err(|err| err.to_string())?;
        for event in observed {
            forward_event(event, events, key);
        }
    }
    if job.settle_ms > 0 {
        tokio::time::sleep(Duration::from_millis(job.settle_ms)).await;
    }
    Ok(())
}

/// Forward a session event; returns `true` when the cached state changed.
fn forward_event(
    event: Event,
    events: &mpsc::UnboundedSender<PoolEvent>,
    key: &EndpointKey,
) -> bool {
    match event {
        Event::Tally(_) => {
            let _ = events.send(PoolEvent::Tally(key.clone()));
            true
        }
        Event::State(_)
        | Event::Version { .. }
        | Event::MemoryName { .. }
        | Event::LastMemory(_) => {
            let _ = events.send(PoolEvent::State(key.clone()));
            true
        }
        Event::Err { code, command } => {
            let _ = events.send(PoolEvent::Log(match command {
                Some(command) => format!("{code} in reply to {command}"),
                None => format!("{code}"),
            }));
            false
        }
        Event::AuthFailed(reason) => {
            let _ = events.send(PoolEvent::Log(format!("authentication failed: {reason}")));
            false
        }
        _ => false,
    }
}

async fn wait_backoff(
    rx: &mut mpsc::UnboundedReceiver<Work>,
    events: &mpsc::UnboundedSender<PoolEvent>,
    key: &EndpointKey,
    backoff: &mut u64,
    error: String,
) -> bool {
    let secs = *backoff;
    let _ = events.send(PoolEvent::Status(
        key.clone(),
        ConnectionStatus::Retrying {
            backoff_secs: secs,
            error,
        },
    ));
    let sleep = tokio::time::sleep(Duration::from_secs(secs));
    tokio::pin!(sleep);
    loop {
        tokio::select! {
            _ = &mut sleep => break,
            work = rx.recv() => {
                match work {
                    None => return false,
                    Some(Work::Exec { reply, .. }) => {
                        let _ = reply.send(Err("not connected".to_string()));
                    }
                    Some(_) => {}
                }
            }
        }
    }
    *backoff = (*backoff * 2).min(MAX_BACKOFF_SECS);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_labels() {
        assert_eq!(ConnectionStatus::Connected.label(), "Connected");
        assert!(ConnectionStatus::Retrying {
            backoff_secs: 4,
            error: "reset".to_string()
        }
        .label()
        .contains("4s"));
        assert!(
            ConnectionStatus::AuthFailed("Password rejected".to_string())
                .label()
                .contains("Authentication failed")
        );
    }
}
