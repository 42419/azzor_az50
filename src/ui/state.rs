//! UI state and the side-effecting actions shared by every page.
//!
//! Tessera state lives in two handles: [`UiState`] is a cloneable snapshot of
//! everything the view needs, while [`Runtime`] owns the client handle for the
//! background device worker. No HID call ever runs on the UI thread.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use tessera_components::image::ImageData;
use tessera_ui::State;

use super::theme::{self, ThemeMode, UiPrefs, PALETTES};
use crate::hid::Transport;
use crate::model::*;
use crate::service::{DeviceClient, DeviceEvent, DeviceEventKind, DeviceSnapshot};

/// Debounce window before an edited setting is written to the mouse.
pub const APPLY_DELAY: Duration = Duration::from_millis(1000);
const TASK_TICK: Duration = Duration::from_millis(80);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Device,
    Dpi,
    Lighting,
    Buttons,
    Macros,
    Advanced,
}

/// Sidebar entries: page, title and subtitle shown in the header.
pub const NAV: [(Page, &str, &str, &str); 6] = [
    (Page::Device, "设备概览", "DEVICE", "实时状态、固件与电量"),
    (Page::Dpi, "灵敏度 DPI", "DPI", "自动识别档位，200 – 12000 DPI"),
    (Page::Lighting, "灯效", "LIGHTING", "灯效模式、速度与颜色"),
    (Page::Buttons, "按键功能", "BUTTONS", "为每个按键指定功能"),
    (
        Page::Macros,
        "宏编辑器",
        "MACROS",
        "录制并下发按键序列到鼠标",
    ),
    (
        Page::Advanced,
        "高级设置",
        "ADVANCED",
        "回报率、去抖、静默高度等",
    ),
];

impl Page {
    pub fn title_sub(self) -> (&'static str, &'static str) {
        for (p, title, _, sub) in NAV {
            if p == self {
                return (title, sub);
            }
        }
        ("", "")
    }
}

/// Polling-rate choices offered in the UI.
pub const RATES: [u16; 4] = [125, 250, 500, 1000];

/// LED effect names indexed by their wire mode.
pub const EFFECTS: [&str; 8] = [
    "关闭", "常亮", "呼吸", "彩虹", "反应", "流光", "多彩", "双色",
];

/// Quick-pick colour presets shown under the colour sliders.
pub const PRESETS: [[u8; 3]; 9] = [
    [0, 169, 224],
    [46, 204, 143],
    [114, 92, 255],
    [236, 72, 153],
    [255, 82, 82],
    [255, 150, 40],
    [255, 214, 64],
    [120, 200, 255],
    [235, 238, 245],
];

/// Named buttons shown on the mouse diagram.
pub const KEY_NAMES: [&str; 6] = ["左键", "右键", "中键", "侧键 后", "侧键 前", "DPI 键"];

#[derive(Clone)]
pub struct DevView {
    pub connected: bool,
    pub wired: bool,
    pub battery: u8,
    pub charging: bool,
    pub online: bool,
    pub fw: u16,
    pub identify: String,
    pub transport: String,
    pub sensor: u16,
    pub sensor_code: u8,
    pub active_stage: Option<u8>,
    pub stage_count: Option<u8>,
    pub error: String,
}

impl Default for DevView {
    fn default() -> DevView {
        DevView {
            connected: false,
            wired: true,
            battery: 0,
            charging: false,
            online: false,
            fw: 0,
            identify: String::new(),
            transport: String::new(),
            sensor: 0,
            sensor_code: 0,
            active_stage: None,
            stage_count: None,
            error: "等待设备连接…".into(),
        }
    }
}

impl DevView {
    pub fn sensor_label(&self) -> String {
        if !self.connected || self.sensor == 0 {
            "—".to_string()
        } else {
            format!("0x{:04X}", self.sensor)
        }
    }
}

#[derive(Clone)]
pub struct UiState {
    pub s: Settings,
    pub page: Page,
    pub sel_key: usize,
    pub sel_macro: usize,
    pub sel_dpi_color: usize,
    pub confirm_reset: bool,
    pub capture_dialog: bool,
    pub log_open: bool,
    pub toast: String,
    pub dev: DevView,
    pub log: Vec<String>,
    pub mouse_img: Option<ImageData>,
    pub prefs: UiPrefs,
    pub system_dark: bool,
    /// Edited items waiting for their one-second debounce to expire.
    pub pending: BTreeMap<SettingItem, Instant>,
    /// Requests already handed to the device worker and awaiting a result.
    pub in_flight: BTreeSet<SettingItem>,
    /// Items edited offline; written once the mouse connects.
    pub queued: BTreeSet<SettingItem>,
}

impl UiState {
    pub fn new() -> UiState {
        UiState {
            s: load(),
            page: Page::Device,
            sel_key: 5,
            sel_macro: 0,
            sel_dpi_color: 0,
            confirm_reset: false,
            capture_dialog: false,
            log_open: false,
            toast: String::new(),
            dev: DevView::default(),
            log: Vec::new(),
            mouse_img: crate::ui::widgets::mouse_image(),
            prefs: theme::load_prefs(),
            system_dark: theme::system_prefers_dark().unwrap_or(true),
            pending: BTreeMap::new(),
            in_flight: BTreeSet::new(),
            queued: BTreeSet::new(),
        }
    }

    pub fn palette_index(&self) -> usize {
        self.prefs.palette_index()
    }

    pub fn is_dark(&self) -> bool {
        self.prefs.is_dark(self.system_dark)
    }
}

pub struct Runtime {
    pub client: DeviceClient,
}

impl Runtime {
    pub fn new() -> Runtime {
        Runtime {
            client: DeviceClient::start(),
        }
    }
}

pub fn toast(st: State<UiState>, msg: &str) {
    st.with_mut(|s| s.toast = msg.to_string());
}

/// Applies a settings edit and starts (or restarts) that item's one-second
/// debounce timer. UI-only selections should mutate state directly instead.
pub fn edit(st: State<UiState>, item: SettingItem, f: impl FnOnce(&mut UiState)) {
    let now = Instant::now();
    st.with_mut(|u| {
        let before = u.s.clone();
        f(u);
        if u.s != before {
            u.pending.insert(item, now);
            u.toast = format!("等待 1 秒自动应用：{}", item.label());
        }
    });
}

/// Convenience wrapper for edits that only touch the settings snapshot.
pub fn edit_setting(st: State<UiState>, item: SettingItem, f: impl FnOnce(&mut Settings)) {
    edit(st, item, |u| f(&mut u.s));
}

/// Mutates and persists local-only data (macro scripts), never scheduling a
/// hardware write. Macro data is only uploaded by an explicit push so editing
/// a script can never send a half-finished macro to the mouse.
pub fn edit_local_setting(st: State<UiState>, f: impl FnOnce(&mut Settings)) {
    let snapshot = st.with_mut(|u| {
        f(&mut u.s);
        u.s.clone()
    });
    save(&snapshot);
}

pub fn connect(st: State<UiState>, rt: State<Runtime>) {
    rt.with(|r| r.client.connect());
    toast(st, "正在查找设备…");
}

pub fn refresh(st: State<UiState>, rt: State<Runtime>) {
    rt.with(|r| r.client.refresh());
    toast(st, "正在刷新设备状态…");
}

pub fn save_local(st: State<UiState>) {
    let snapshot = st.with(|s| s.s.clone());
    save(&snapshot);
    toast(st, "配置已保存到本机");
}

pub fn reset_defaults(st: State<UiState>, rt: State<Runtime>) {
    let fresh = Settings::default();
    save(&fresh);
    let connected = st.with(|u| u.dev.connected);
    st.with_mut(|u| {
        u.s = fresh.clone();
        u.pending.clear();
        u.in_flight.clear();
        u.queued.clear();
        u.confirm_reset = false;
        u.sel_macro = 0;
        u.sel_key = 5;
        u.sel_dpi_color = 0;
        u.toast = if connected {
            "正在恢复默认设置…".into()
        } else {
            "已恢复本机默认设置（设备未连接）".into()
        };
    });
    if connected {
        rt.with(|r| r.client.reset(fresh));
    }
}

fn persist_prefs(st: State<UiState>) {
    let prefs = st.with(|u| u.prefs);
    theme::save_prefs(&prefs);
}

pub fn set_theme_mode(st: State<UiState>, mode: ThemeMode) {
    let changed = st.with_mut(|u| {
        if u.prefs.mode == mode {
            false
        } else {
            u.prefs.mode = mode;
            true
        }
    });
    if changed {
        persist_prefs(st);
        toast(st, &format!("主题模式：{}", mode.label()));
    }
}

pub fn toggle_theme(st: State<UiState>) {
    let dark_now = st.with(|u| u.is_dark());
    let target = if dark_now {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    };
    st.with_mut(|u| u.prefs.mode = target);
    persist_prefs(st);
    toast(st, &format!("已切换为{}主题", target.label()));
}

pub fn set_palette(st: State<UiState>, index: usize) {
    let index = index.min(PALETTES.len() - 1);
    let changed = st.with_mut(|u| {
        let next = index as u8;
        if u.prefs.palette == next {
            false
        } else {
            u.prefs.palette = next;
            true
        }
    });
    if changed {
        persist_prefs(st);
        toast(st, &format!("主题配色：{}", PALETTES[index].name));
    }
}

pub fn cycle_palette(st: State<UiState>) {
    let current = st.with(|u| u.palette_index());
    set_palette(st, (current + 1) % PALETTES.len());
}

/// Sends one item immediately, bypassing the debounce timer.
pub fn flush_item_now(st: State<UiState>, rt: State<Runtime>, item: SettingItem) {
    let connected = st.with(|u| u.dev.connected);
    let settings = st.with_mut(|u| {
        u.pending.remove(&item);
        if connected {
            u.queued.remove(&item);
            u.in_flight.insert(item);
            u.toast = format!("正在写入：{}", item.label());
        } else {
            u.queued.insert(item);
            u.toast = format!("已保存到本机，连接后下发：{}", item.label());
        }
        u.s.clone()
    });
    save(&settings);
    if connected {
        rt.with(|r| r.client.apply(item, settings));
    }
}

pub fn push_macro(st: State<UiState>, rt: State<Runtime>, idx: usize) {
    let idx = st.with(|u| idx.min(u.s.macros.len().saturating_sub(1)));
    flush_item_now(st, rt, SettingItem::Macro(idx as u8));
}

/// Flushes one debounced item: writes it when connected, otherwise queues it
/// locally so only that item is sent once the mouse connects.
fn dispatch_due_item(st: State<UiState>, rt: State<Runtime>, item: SettingItem) {
    let (connected, settings) = st.with_mut(|u| {
        u.pending.remove(&item);
        let connected = u.dev.connected;
        if connected {
            u.in_flight.insert(item);
            u.toast = format!("正在写入：{}", item.label());
        } else {
            u.queued.insert(item);
            u.toast = format!("已保存到本机，连接后下发：{}", item.label());
        }
        (connected, u.s.clone())
    });
    save(&settings);
    if connected {
        rt.with(|r| r.client.apply(item, settings));
    }
}

fn send_queued_item(st: State<UiState>, rt: State<Runtime>, item: SettingItem) {
    let settings = st.with_mut(|u| {
        u.queued.remove(&item);
        u.pending.remove(&item);
        u.in_flight.insert(item);
        u.toast = format!("正在写入：{}", item.label());
        u.s.clone()
    });
    rt.with(|r| r.client.apply(item, settings));
}

fn apply_snapshot(st: State<UiState>, rt: State<Runtime>, snap: &DeviceSnapshot) {
    let was_connected = st.with(|u| u.dev.connected);
    let mut queued_to_send: Vec<SettingItem> = Vec::new();
    let mut active_changed = false;
    st.with_mut(|u| {
        let info = snap.info.as_ref();
        let transport = match snap.transport {
            Some(Transport::Feature) => "Feature Report",
            Some(Transport::Interrupt) => "Interrupt Pipe",
            None => "—",
        };
        u.dev = DevView {
            connected: snap.connected,
            wired: snap.wired,
            battery: info.map(crate::device::pct_battery).unwrap_or(0),
            charging: info.map(|i| i.charging != 0).unwrap_or(false),
            online: info.map(|i| i.online).unwrap_or(false),
            fw: info.map(|i| i.fw).unwrap_or(0),
            identify: info
                .map(|i| {
                    String::from_utf8_lossy(&i.identify)
                        .trim_end_matches('\0')
                        .to_string()
                })
                .unwrap_or_default(),
            transport: transport.to_string(),
            sensor: info.map(|i| i.sensor).unwrap_or(0),
            sensor_code: info.map(|i| i.sensor_code).unwrap_or(0),
            active_stage: info.and_then(|i| i.active_stage),
            stage_count: info.and_then(|i| i.stage_count),
            error: snap.error.clone(),
        };
        u.log = snap.log.clone();
        if snap.connected {
            if let Some(active) = info.and_then(|i| i.active_stage) {
                // Follow the mouse's hardware DPI button unless a DPI write is
                // being edited or is already in flight.
                if !u.pending.contains_key(&SettingItem::Dpi)
                    && !u.in_flight.contains(&SettingItem::Dpi)
                    && !u.queued.contains(&SettingItem::Dpi)
                {
                    // The status reply also reports the number of enabled DPI
                    // stages stored on the mouse; adopt it so the page mirrors
                    // the device instead of assuming the five stock defaults.
                    if let Some(count) = info.and_then(|i| i.stage_count) {
                        let count = count.clamp(1, 5);
                        if u.s.dpi_count != count {
                            u.s.dpi_count = count;
                            active_changed = true;
                        }
                    }
                    let max_stage = u.s.dpi_count.saturating_sub(1).min(4);
                    let idx = active.min(max_stage);
                    if u.s.dpi_active != idx {
                        u.s.dpi_active = idx;
                        active_changed = true;
                    }
                }
            }
            if !was_connected && !u.queued.is_empty() {
                queued_to_send = u.queued.iter().copied().collect();
                u.queued.clear();
            }
        }
        if !was_connected && snap.connected {
            u.toast = "设备已连接，状态每 2 秒自动刷新".into();
        } else if was_connected && !snap.connected {
            u.toast = "设备已断开，正在等待重新连接…".into();
        }
    });
    if active_changed {
        let snapshot = st.with(|u| u.s.clone());
        save(&snapshot);
    }
    for item in queued_to_send {
        send_queued_item(st, rt, item);
    }
}

fn handle_event(st: State<UiState>, ev: &DeviceEvent) {
    let msg = match &ev.kind {
        DeviceEventKind::Applied { item, ok } => {
            let queue_offline = st.with_mut(|u| {
                u.in_flight.remove(item);
                if !*ok && !u.dev.connected {
                    u.queued.insert(*item);
                    true
                } else {
                    false
                }
            });
            if *ok {
                format!("已应用：{}", item.label())
            } else if queue_offline {
                format!("{} 未下发，连接后自动重试", item.label())
            } else {
                format!("应用失败：{}", item.label())
            }
        }
        DeviceEventKind::Reset { ok } => {
            if *ok {
                "已恢复默认设置并写入设备".into()
            } else {
                "恢复默认设置失败".into()
            }
        }
        DeviceEventKind::Refreshed => "设备状态已刷新".into(),
        DeviceEventKind::ConnectFailed => "连接失败，请检查数据线或接收器".into(),
    };
    toast(st, &msg);
}

/// UI task that drains worker snapshots and flushes debounced setting edits.
pub fn start_status_loop(st: State<UiState>, rt: State<Runtime>) -> tessera_ui::Task {
    tessera_ui::spawn(tessera_ui::Dispatcher::Ui, async move {
        let mut last_rev = 0u64;
        let mut last_event = 0u64;
        loop {
            let revision = rt.with(|r| r.client.revision());
            if revision != last_rev {
                let snap = rt.with(|r| r.client.snapshot());
                last_rev = snap.revision;
                apply_snapshot(st, rt, &snap);
                for ev in &snap.events {
                    if ev.id > last_event {
                        last_event = ev.id;
                        handle_event(st, ev);
                    }
                }
            }
            let due: Vec<SettingItem> = st.with(|u| {
                u.pending
                    .iter()
                    .filter(|(_, t)| t.elapsed() >= APPLY_DELAY)
                    .map(|(item, _)| *item)
                    .collect()
            });
            for item in due {
                dispatch_due_item(st, rt, item);
            }
            tokio::time::sleep(TASK_TICK).await;
        }
    })
}
