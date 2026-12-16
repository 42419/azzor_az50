//! UI state and the side-effecting actions shared by every page.
//!
//! Tessera state lives in two handles: [`UiState`] is a cloneable snapshot of
//! everything the view needs, while [`Runtime`] owns the HID link and is only
//! ever touched through `with` / `with_mut`.

use tessera_components::image::ImageData;
use tessera_ui::State;

use super::theme::{self, ThemeMode, UiPrefs, PALETTES};
use crate::device::Link;
use crate::model::*;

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
    (Page::Dpi, "灵敏度 DPI", "DPI", "5 档可调，200 – 12000 DPI"),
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
            error: "未连接".into(),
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
    pub link: Link,
}

impl Runtime {
    pub fn new() -> Runtime {
        Runtime { link: Link::new() }
    }
}

fn pull(st: State<UiState>, rt: State<Runtime>) {
    let (dev, log) = rt.with(|r| {
        let l = &r.link;
        let info = l.info.as_ref();
        let transport = match l.dev.as_ref().map(|d| d.transport) {
            Some(crate::hid::Transport::Feature) => "Feature Report",
            Some(crate::hid::Transport::Interrupt) => "Interrupt Pipe",
            None => "—",
        };
        let dev = DevView {
            connected: l.is_connected(),
            wired: l.wired,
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
            error: l.last_error.clone(),
        };
        (dev, l.log.clone())
    });
    st.with_mut(|s| {
        s.dev = dev;
        s.log = log;
    });
}

pub fn toast(st: State<UiState>, msg: &str) {
    st.with_mut(|s| s.toast = msg.to_string());
}

pub fn connect(st: State<UiState>, rt: State<Runtime>) {
    rt.with_mut(|r| {
        let ok = r.link.connect();
        if ok {
            r.link.refresh();
        }
    });
    pull(st, rt);
    let ok = st.with(|s| s.dev.connected);
    toast(
        st,
        if ok {
            "设备已连接"
        } else {
            "未找到设备，请检查接收器或数据线"
        },
    );
}

pub fn apply_all(st: State<UiState>, rt: State<Runtime>) {
    let snapshot = st.with(|s| s.s.clone());
    let ok = rt.with_mut(|r| {
        if !r.link.is_connected() {
            return false;
        }
        let ok = r.link.apply_all(&snapshot);
        r.link.refresh();
        ok
    });
    save(&snapshot);
    pull(st, rt);
    toast(
        st,
        if ok {
            "已应用到鼠标并保存"
        } else {
            "部分设置下发失败"
        },
    );
}

pub fn save_local(st: State<UiState>) {
    let snapshot = st.with(|s| s.s.clone());
    save(&snapshot);
    toast(st, "配置已保存到本机");
}

pub fn reset_defaults(st: State<UiState>, rt: State<Runtime>) {
    let fresh = Settings::default();
    save(&fresh);
    st.with_mut(|s| {
        s.s = fresh.clone();
        s.confirm_reset = false;
        s.sel_macro = 0;
        s.sel_key = 5;
        s.sel_dpi_color = 0;
    });
    rt.with_mut(|r| {
        if r.link.is_connected() {
            r.link.reset();
            let ok = r.link.apply_all(&fresh);
            let _ = ok;
            r.link.refresh();
        }
    });
    pull(st, rt);
    toast(st, "已恢复默认设置");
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

pub fn push_macro(st: State<UiState>, rt: State<Runtime>, idx: usize) {
    let m = st.with(|s| s.s.macros.get(idx).cloned());
    let ok = match m {
        Some(m) => rt.with_mut(|r| r.link.is_connected() && r.link.write_macro(&m)),
        None => false,
    };
    pull(st, rt);
    toast(
        st,
        if ok {
            "宏已下发"
        } else {
            "宏下发失败（请先连接设备）"
        },
    );
}

pub fn set_rate_now(st: State<UiState>, rt: State<Runtime>, rate: u16) {
    st.with_mut(|s| s.s.rate = rate);
    let sent = rt.with_mut(|r| r.link.is_connected() && r.link.set_rate(rate));
    pull(st, rt);
    if sent {
        toast(st, &format!("回报率设为 {} Hz", rate));
    }
}
