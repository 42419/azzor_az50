//! Dedicated HID worker thread.
//!
//! All blocking HID calls run on one background thread; the UI talks to it via
//! non-blocking requests and reads immutable snapshots. The worker also polls
//! the `0x30` status report every two seconds while connected and quietly
//! reconnects when the mouse is unplugged or asleep.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use crate::device::Link;
use crate::hid::{Info, Transport};
use crate::model::{SettingItem, Settings};

pub const POLL_INTERVAL: Duration = Duration::from_secs(2);
pub const RECONNECT_INTERVAL: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeviceEventKind {
    Applied { item: SettingItem, ok: bool },
    Reset { ok: bool },
    Refreshed,
    ConnectFailed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceEvent {
    pub id: u64,
    pub kind: DeviceEventKind,
}

/// Immutable view of the worker's device state for the UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceSnapshot {
    pub revision: u64,
    pub connected: bool,
    pub wired: bool,
    pub transport: Option<Transport>,
    pub info: Option<Info>,
    pub error: String,
    pub log: Vec<String>,
    /// Recent events kept in order so a fast UI tick never drops one.
    pub events: Vec<DeviceEvent>,
}

impl DeviceSnapshot {
    fn disconnected() -> DeviceSnapshot {
        DeviceSnapshot {
            revision: 0,
            connected: false,
            wired: true,
            transport: None,
            info: None,
            error: String::new(),
            log: Vec::new(),
            events: Vec::new(),
        }
    }
}

enum DeviceRequest {
    Connect,
    Refresh,
    Apply {
        item: SettingItem,
        settings: Settings,
    },
    Reset {
        settings: Settings,
    },
}

/// UI-side handle for the device worker.
#[derive(Clone)]
pub struct DeviceClient {
    tx: Sender<DeviceRequest>,
    shared: Arc<Mutex<DeviceSnapshot>>,
}

impl DeviceClient {
    pub fn start() -> DeviceClient {
        let (tx, rx) = mpsc::channel();
        let shared = Arc::new(Mutex::new(DeviceSnapshot::disconnected()));
        let worker_shared = Arc::clone(&shared);
        let spawned = thread::Builder::new()
            .name("azzor-device".into())
            .spawn(move || Worker::new(worker_shared).run(rx));
        if let Err(err) = spawned {
            let mut guard = lock(&shared);
            guard.error = format!("设备线程启动失败: {err}");
            guard.revision = 1;
        }
        DeviceClient { tx, shared }
    }

    fn send(&self, req: DeviceRequest) {
        if self.tx.send(req).is_err() {
            let mut guard = lock(&self.shared);
            guard.error = "设备线程已停止，请重新启动程序".into();
            guard.revision += 1;
        }
    }

    pub fn revision(&self) -> u64 {
        lock(&self.shared).revision
    }

    pub fn snapshot(&self) -> DeviceSnapshot {
        lock(&self.shared).clone()
    }

    pub fn connect(&self) {
        self.send(DeviceRequest::Connect);
    }

    pub fn refresh(&self) {
        self.send(DeviceRequest::Refresh);
    }

    pub fn apply(&self, item: SettingItem, settings: Settings) {
        self.send(DeviceRequest::Apply { item, settings });
    }

    pub fn reset(&self, settings: Settings) {
        self.send(DeviceRequest::Reset { settings });
    }
}

fn lock(shared: &Mutex<DeviceSnapshot>) -> MutexGuard<'_, DeviceSnapshot> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

struct Worker {
    link: Link,
    shared: Arc<Mutex<DeviceSnapshot>>,
    revision: u64,
    event_id: u64,
    next_poll: Instant,
    next_connect: Instant,
}

impl Worker {
    fn new(shared: Arc<Mutex<DeviceSnapshot>>) -> Worker {
        let now = Instant::now();
        Worker {
            link: Link::new(),
            shared,
            revision: 0,
            event_id: 0,
            next_poll: now + POLL_INTERVAL,
            next_connect: now,
        }
    }

    fn run(&mut self, rx: Receiver<DeviceRequest>) {
        loop {
            self.tick();
            let wait = if self.link.is_connected() {
                self.next_poll.saturating_duration_since(Instant::now())
            } else {
                self.next_connect.saturating_duration_since(Instant::now())
            };
            match rx.recv_timeout(wait) {
                Ok(req) => self.handle(req),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        if self.link.is_connected() {
            if now >= self.next_poll {
                self.poll();
            }
        } else if now >= self.next_connect {
            self.auto_connect();
        }
    }

    fn auto_connect(&mut self) {
        let log_len = self.link.log.len();
        let previous_error = self.link.last_error.clone();
        let ok = self.link.connect();
        if ok {
            self.next_poll = Instant::now() + POLL_INTERVAL;
        } else {
            // Quiet retries: keep the first diagnostic instead of repeating
            // the full HID interface enumeration every three seconds.
            self.link.log.truncate(log_len);
            self.link.last_error = if previous_error.is_empty() {
                "等待设备连接…".into()
            } else {
                previous_error
            };
            self.next_connect = Instant::now() + RECONNECT_INTERVAL;
        }
        self.publish(None);
    }

    fn manual_connect(&mut self) {
        let ok = self.link.connect();
        if ok {
            self.next_poll = Instant::now() + POLL_INTERVAL;
            self.publish(None);
        } else {
            self.next_connect = Instant::now() + RECONNECT_INTERVAL;
            self.publish(Some(DeviceEventKind::ConnectFailed));
        }
    }

    fn poll(&mut self) {
        self.link.refresh();
        if self.link.is_connected() {
            self.next_poll = Instant::now() + POLL_INTERVAL;
        } else {
            self.next_connect = Instant::now() + RECONNECT_INTERVAL;
        }
        self.publish(None);
    }

    fn handle(&mut self, req: DeviceRequest) {
        match req {
            DeviceRequest::Connect => self.manual_connect(),
            DeviceRequest::Refresh => {
                if self.link.is_connected() {
                    self.poll();
                    if self.link.is_connected() {
                        self.publish(Some(DeviceEventKind::Refreshed));
                    }
                } else {
                    self.manual_connect();
                }
            }
            DeviceRequest::Apply { item, settings } => {
                let ok = self.link.is_connected() && self.link.apply_item(item, &settings);
                if self.link.is_connected() {
                    self.poll();
                }
                self.publish(Some(DeviceEventKind::Applied { item, ok }));
            }
            DeviceRequest::Reset { settings } => {
                let ok = if self.link.is_connected() {
                    let reset_ok = self.link.reset();
                    let apply_ok = self.link.apply_all(&settings);
                    self.poll();
                    reset_ok && apply_ok
                } else {
                    false
                };
                self.publish(Some(DeviceEventKind::Reset { ok }));
            }
        }
    }

    fn publish(&mut self, event: Option<DeviceEventKind>) {
        let mut guard = lock(&self.shared);
        let connected = self.link.is_connected();
        let transport = self.link.dev.as_ref().map(|d| d.transport);
        let info = self.link.info.clone();
        let error = self.link.last_error.clone();
        let log = self.link.log.clone();
        let changed = guard.connected != connected
            || guard.wired != self.link.wired
            || guard.transport != transport
            || guard.info != info
            || guard.error != error
            || guard.log != log;
        let event = event.map(|kind| {
            self.event_id += 1;
            DeviceEvent {
                id: self.event_id,
                kind,
            }
        });
        if !changed && event.is_none() {
            return;
        }
        self.revision += 1;
        guard.revision = self.revision;
        guard.connected = connected;
        guard.wired = self.link.wired;
        guard.transport = transport;
        guard.info = info;
        guard.error = error;
        guard.log = log;
        if let Some(ev) = event {
            guard.events.push(ev);
            if guard.events.len() > 64 {
                let overflow = guard.events.len() - 64;
                guard.events.drain(0..overflow);
            }
        }
    }
}
