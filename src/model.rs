//! Settings model, key-function catalogue, persistence.

use crate::fileio;
use crate::ini::{parse_u16_list, Ini};

pub const VID: u16 = 0x088D;
pub const PID_WIRED: u16 = 0x052E;
pub const PID_WIRELESS: u16 = 0x052F;
pub const IDENTIFY: [u8; 4] = [0x4D, 0x31, 0x35, 0x36]; // "M156"

pub const DPI_MIN: u16 = 200;
pub const DPI_MAX: u16 = 12000;
pub const DPI_STEP: u16 = 100;
pub const SENSOR_DEFAULT: u16 = 0x3311;
pub const DEFAULT_DPI_COLORS: [[u8; 3]; 5] = [
    [255, 0, 0],
    [0, 255, 0],
    [0, 0, 255],
    [255, 0, 255],
    [255, 255, 0],
];

/// Sensor 0x3325 supports this discrete list instead of a uniform range.
pub const SENSOR2_DPISET: [u16; 59] = [
    200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800,
    1900, 2000, 2100, 2200, 2300, 2400, 2500, 2600, 2700, 2800, 2900, 3000, 3100, 3200, 3300, 3400,
    3500, 3600, 3700, 3800, 3900, 4000, 4100, 4200, 4300, 4400, 4500, 4600, 4700, 4800, 4900, 5000,
    5500, 6000, 6400, 7000, 7500, 8000, 8500, 9000, 9500, 10000,
];

/// Rounds a DPI value to the nearest 100 DPI step within the stock range.
pub fn dpi_round(v: u16) -> u16 {
    let c = v.clamp(DPI_MIN, DPI_MAX);
    let steps = (c - DPI_MIN + DPI_STEP / 2) / DPI_STEP;
    (DPI_MIN + steps * DPI_STEP).min(DPI_MAX)
}

/// Maps a DPI value to the hardware code sent in command `0x05`.
///
/// The stock driver never sends the numeric DPI: it looks the value up in the
/// sensor table parsed from `MS.ini` and sends the table's 16-bit index code.
/// For sensor 0x3311 (`DPIRANGE=200,12000,100,1,1`) the code is 1-based over
/// 200..12000 in 100 DPI steps: 800 -> 7, 1600 -> 15, 12000 -> 119.
/// For sensor 0x3325 (`DPISET=...`) the code is the 1-based position in the
/// discrete list.
pub fn dpi_hw_code_for(sensor: u16, dpi: u16) -> u16 {
    let rounded = dpi_round(dpi);
    if sensor == 0x3325 {
        let target = rounded.min(10000);
        let mut best_idx = 0usize;
        let mut best_diff = u16::MAX;
        for (idx, &value) in SENSOR2_DPISET.iter().enumerate() {
            let diff = value.abs_diff(target);
            if diff < best_diff {
                best_diff = diff;
                best_idx = idx;
            }
        }
        return best_idx as u16 + 1;
    }
    (rounded - DPI_MIN) / DPI_STEP + 1
}

/// Logical setting groups. Each edit marks one item dirty and auto-applies
/// only that item's protocol command after the one-second debounce.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum SettingItem {
    Dpi,
    DpiColors,
    Led,
    Key(u8),
    Macro(u8),
    Rate,
    Debounce,
    Lod,
    Ripple,
    AngleSnap,
    MotionSync,
    Efficiency,
    Sleep,
    Wakeup,
}

impl SettingItem {
    /// Wire command written when this item is auto-applied.
    pub fn command(self) -> u8 {
        match self {
            SettingItem::Dpi => 0x05,
            SettingItem::DpiColors => 0x06,
            SettingItem::Led => 0x08,
            SettingItem::Key(_) => 0x04,
            SettingItem::Macro(_) => 0x0E,
            SettingItem::Rate => 0x07,
            SettingItem::Debounce => 0x0A,
            SettingItem::Lod => 0x09,
            SettingItem::Ripple => 0x10,
            SettingItem::AngleSnap => 0x11,
            SettingItem::MotionSync => 0x12,
            SettingItem::Efficiency => 0x13,
            SettingItem::Sleep => 0x0B,
            SettingItem::Wakeup => 0x0C,
        }
    }

    pub fn label(self) -> String {
        match self {
            SettingItem::Dpi => "DPI 档位".into(),
            SettingItem::DpiColors => "DPI 档位颜色".into(),
            SettingItem::Led => "灯效".into(),
            SettingItem::Key(i) => format!("按键 {}", i + 1),
            SettingItem::Macro(i) => format!("宏 {}", i + 1),
            SettingItem::Rate => "回报率".into(),
            SettingItem::Debounce => "去抖".into(),
            SettingItem::Lod => "静默高度".into(),
            SettingItem::Ripple => "涟漪控制".into(),
            SettingItem::AngleSnap => "直线修正".into(),
            SettingItem::MotionSync => "运动同步".into(),
            SettingItem::Efficiency => "省电模式".into(),
            SettingItem::Sleep => "休眠设置".into(),
            SettingItem::Wakeup => "移动唤醒".into(),
        }
    }
}

// Key functions use the stock driver's native encoding:
// `type << 24 | code` (see CDevSprime::keyinfo_to_hardware_code).  The
// 24-bit hardware matrix value sent to the mouse is produced by
// `key_hw_value` below, transcribed table-for-table from the original
// binary.

/// Key-function id for "left click".
pub const FN_LEFT: u32 = 0x0100_0011;
/// Key-function id for "right click".
pub const FN_RIGHT: u32 = 0x0100_0013;
pub const FN_MIDDLE: u32 = 0x0100_0012;
pub const FN_FORWARD: u32 = 0x0100_0014;
pub const FN_BACKWARD: u32 = 0x0100_0015;
pub const FN_SCROLL_UP: u32 = 0x0100_0019;
pub const FN_SCROLL_DOWN: u32 = 0x0100_001A;
pub const FN_DPI_CYCLE: u32 = 0x0800_00AA;
pub const FN_DPI_UP: u32 = 0x0800_00AB;
pub const FN_DPI_DOWN: u32 = 0x0800_00AC;
/// Stock firmware's "disabled" key code.
pub const FN_DISABLE: u32 = 0x0800_00A2;

const APP_NAME: &str = "AZZOR";
const SETTINGS_FILE: &str = "settings.ini";

#[derive(Clone, Copy, PartialEq)]
pub struct KeyFn {
    pub id: u32,
    pub group: u8,
    pub name: &'static str,
    pub en: &'static str,
}

pub const G_MOUSE: u8 = 0;
pub const G_DPI: u8 = 1;
pub const G_MEDIA: u8 = 2;
pub const G_ADV: u8 = 3;
pub const G_MACRO: u8 = 4;
pub const G_DISABLE: u8 = 5;

pub static FN_TABLE: &[KeyFn] = &[
    KeyFn {
        id: FN_LEFT,
        group: G_MOUSE,
        name: "左键",
        en: "Left click",
    },
    KeyFn {
        id: FN_RIGHT,
        group: G_MOUSE,
        name: "右键",
        en: "Right click",
    },
    KeyFn {
        id: FN_MIDDLE,
        group: G_MOUSE,
        name: "中键",
        en: "Middle click",
    },
    KeyFn {
        id: FN_BACKWARD,
        group: G_MOUSE,
        name: "后退",
        en: "Back",
    },
    KeyFn {
        id: FN_FORWARD,
        group: G_MOUSE,
        name: "前进",
        en: "Forward",
    },
    KeyFn {
        id: FN_SCROLL_UP,
        group: G_MOUSE,
        name: "向上滚动",
        en: "Scroll up",
    },
    KeyFn {
        id: FN_SCROLL_DOWN,
        group: G_MOUSE,
        name: "向下滚动",
        en: "Scroll down",
    },
    KeyFn {
        id: FN_DPI_CYCLE,
        group: G_DPI,
        name: "DPI 循环切换",
        en: "DPI cycle",
    },
    KeyFn {
        id: FN_DPI_UP,
        group: G_DPI,
        name: "DPI 增加",
        en: "DPI up",
    },
    KeyFn {
        id: FN_DPI_DOWN,
        group: G_DPI,
        name: "DPI 降低",
        en: "DPI down",
    },
    KeyFn {
        id: 0x0400_0021,
        group: G_MEDIA,
        name: "媒体播放器",
        en: "Media player",
    },
    KeyFn {
        id: 0x0400_0022,
        group: G_MEDIA,
        name: "播放 / 暂停",
        en: "Play / Pause",
    },
    KeyFn {
        id: 0x0400_0023,
        group: G_MEDIA,
        name: "停止",
        en: "Stop",
    },
    KeyFn {
        id: 0x0400_0024,
        group: G_MEDIA,
        name: "上一曲",
        en: "Previous track",
    },
    KeyFn {
        id: 0x0400_0025,
        group: G_MEDIA,
        name: "下一曲",
        en: "Next track",
    },
    KeyFn {
        id: 0x0400_0026,
        group: G_MEDIA,
        name: "音量 +",
        en: "Volume up",
    },
    KeyFn {
        id: 0x0400_0027,
        group: G_MEDIA,
        name: "音量 −",
        en: "Volume down",
    },
    KeyFn {
        id: 0x0400_0028,
        group: G_MEDIA,
        name: "静音",
        en: "Mute",
    },
    KeyFn {
        id: 0x0400_0029,
        group: G_MEDIA,
        name: "亮度 +",
        en: "Brightness up",
    },
    KeyFn {
        id: 0x0400_002A,
        group: G_MEDIA,
        name: "亮度 −",
        en: "Brightness down",
    },
    KeyFn {
        id: 0x0400_0030,
        group: G_MEDIA,
        name: "邮件",
        en: "Mail",
    },
    KeyFn {
        id: 0x0400_0031,
        group: G_MEDIA,
        name: "计算器",
        en: "Calculator",
    },
    KeyFn {
        id: 0x0400_0032,
        group: G_MEDIA,
        name: "资源管理器",
        en: "Explorer",
    },
    KeyFn {
        id: 0x0400_0033,
        group: G_MEDIA,
        name: "搜索",
        en: "Search",
    },
    KeyFn {
        id: 0x0400_0034,
        group: G_MEDIA,
        name: "浏览器主页",
        en: "Browser home",
    },
    KeyFn {
        id: 0x0400_0035,
        group: G_MEDIA,
        name: "浏览器后退",
        en: "Browser back",
    },
    KeyFn {
        id: 0x0400_0036,
        group: G_MEDIA,
        name: "浏览器前进",
        en: "Browser forward",
    },
    KeyFn {
        id: 0x0400_0037,
        group: G_MEDIA,
        name: "浏览器停止",
        en: "Browser stop",
    },
    KeyFn {
        id: 0x0400_0038,
        group: G_MEDIA,
        name: "刷新",
        en: "Refresh",
    },
    KeyFn {
        id: 0x0400_0039,
        group: G_MEDIA,
        name: "收藏夹",
        en: "Favorites",
    },
    KeyFn {
        id: 0x0600_0043,
        group: G_ADV,
        name: "撤销",
        en: "Undo",
    },
    KeyFn {
        id: 0x0600_0048,
        group: G_ADV,
        name: "保存",
        en: "Save",
    },
    KeyFn {
        id: 0x0600_0051,
        group: G_ADV,
        name: "关闭窗口",
        en: "Close window",
    },
    KeyFn {
        id: 0x0600_0052,
        group: G_ADV,
        name: "锁定电脑",
        en: "Lock PC",
    },
    KeyFn {
        id: 0x0600_0054,
        group: G_ADV,
        name: "运行程序",
        en: "Run",
    },
    KeyFn {
        id: 0x0600_0055,
        group: G_ADV,
        name: "显示桌面",
        en: "Show desktop",
    },
    KeyFn {
        id: 0x0600_0056,
        group: G_ADV,
        name: "放大",
        en: "Zoom in",
    },
    KeyFn {
        id: 0x0600_0057,
        group: G_ADV,
        name: "缩小",
        en: "Zoom out",
    },
    KeyFn {
        id: 0x0600_005A,
        group: G_ADV,
        name: "切换窗口",
        en: "Alt+Tab",
    },
    KeyFn {
        id: FN_DISABLE,
        group: G_DISABLE,
        name: "禁用",
        en: "Disabled",
    },
];

pub fn group_name(g: u8) -> &'static str {
    match g {
        G_MOUSE => "鼠标",
        G_DPI => "DPI",
        G_MEDIA => "多媒体",
        G_ADV => "高级",
        G_MACRO => "宏",
        _ => "其他",
    }
}

pub fn fn_of(id: u32) -> Option<&'static KeyFn> {
    FN_TABLE.iter().find(|f| f.id == id)
}

/// Key-function id that binds a mouse button to macro `id` (1..=10).
pub fn macro_fn(id: u16) -> u32 {
    0x0500_0000 | id as u32
}

pub fn is_macro_fn(id: u32) -> bool {
    id >> 24 == 0x05
}

/// Macro id referenced by a macro key-function id.
pub fn macro_id_of(id: u32) -> Option<u16> {
    if is_macro_fn(id) {
        Some((id & 0xFF_FFFF) as u16)
    } else {
        None
    }
}

/// Converts a key function to the 24-bit hardware matrix code, exactly as
/// `CDevSprime::keyinfo_to_hardware_code` (RVA 0x5AB50) does. `None` mirrors
/// the original's `-1` ("unsupported / no hardware code") result.
pub fn key_hw_value(func: u32, macros: &[Macro]) -> Option<u32> {
    let ty = func >> 24;
    let code = func & 0xFF_FFFF;
    match ty {
        1 => match code {
            0x11 => Some(0x00120), // left
            0x12 => Some(0x00420), // middle
            0x13 => Some(0x00220), // right
            0x14 => Some(0x01020), // forward
            0x15 => Some(0x00820), // backward
            0x17 => Some(0x33240),
            0x19 => Some(0x00130), // wheel up
            0x1A => Some(0x0FF30), // wheel down
            0x1B => Some(0xFF3221),
            0x1C => Some(0x13221),
            _ => None,
        },
        3 | 4 => match code {
            0x21 => Some(0x18390), // media player
            0x22 => Some(0x0CD90), // play / pause
            0x23 => Some(0x0B790), // stop
            0x24 => Some(0x0B690), // previous
            0x25 => Some(0x0B590), // next
            0x26 => Some(0x0E990), // volume up
            0x27 => Some(0x0EA90), // volume down
            0x28 => Some(0x0E290), // mute
            0x29 => Some(0x06F90), // brightness up
            0x2A => Some(0x07090), // brightness down
            0x30 => Some(0x18A90), // mail
            0x31 => Some(0x19290), // calculator
            0x32 => Some(0x19490), // explorer
            0x33 => Some(0x22190), // search
            0x34 => Some(0x22390), // home
            0x35 => Some(0x22490), // browser back
            0x36 => Some(0x22590), // browser forward
            0x37 => Some(0x22690), // browser stop
            0x38 => Some(0x22790), // refresh
            0x39 => Some(0x22A90), // favorites
            _ => None,
        },
        5 => {
            // Exact layout from `keyinfo_to_hardware_code` (RVA 0x5ACF2):
            //   bits 0..7   = 0xA0 (macro key)
            //   bits 8..11  = buffer id (slot + 1)
            //   bits 12..15 = trigger flag (0x2 / 0x4 / 0x1)
            //   bits 16..23 = repeat count (only for trigger mode 0)
            let m = macros.iter().find(|m| m.id as u32 == code)?;
            let (flag, repeat) = match m.trigger {
                1 => (0x40u32, 0u32),
                2 => (0x10u32, 0u32),
                _ => (0x20u32, m.repeat.max(1) as u32),
            };
            let buf_id = ((m.slot as u32) + 1) & 0x0F;
            Some((repeat << 16) | ((flag | buf_id) << 8) | 0xA0)
        }
        6 => match code {
            0x43 => Some(0x1D0180), // undo
            0x48 => Some(0x160180), // save
            0x51 => Some(0x3D0480), // close window
            0x52 => Some(0x0F0880), // lock PC
            0x54 => Some(0x150880), // run
            0x55 => Some(0x070880), // desktop
            0x56 => Some(0x2E0180), // zoom in
            0x57 => Some(0x2D0180), // zoom out
            0x5A => Some(0x4C0580), // task switcher
            _ => None,
        },
        8 => match code {
            0xA2 => Some(0x070), // disabled
            0xA7 => Some(0x170),
            0xA8 => Some(0x250),
            0xA9 => Some(0x350),
            0xAA => Some(0x150), // DPI cycle
            0xAB => Some(0x370), // DPI up
            0xAC => Some(0x270), // DPI down
            0xAE => Some(0x470),
            _ => None,
        },
        _ => None,
    }
}

pub fn fn_label(id: u32, macros: &[Macro]) -> String {
    if is_macro_fn(id) {
        let mid = id & 0xFF_FFFF;
        if let Some(m) = macros.iter().find(|m| m.id as u32 == mid) {
            return format!("宏 · {}", m.name);
        }
        return "宏（空）".into();
    }
    fn_of(id)
        .map(|f| f.name.to_string())
        .unwrap_or_else(|| format!("未知 0x{:08X}", id))
}

/// Maps ids written by the earlier pre-protocol build of this app onto the
/// stock driver's native encoding. Unknown ids are returned unchanged.
pub(crate) fn migrate_old_fn(id: u32) -> u32 {
    if id >> 24 == 0x05 && id & 0x00FF_0000 != 0 {
        return macro_fn(((id >> 16) & 0xFF) as u16);
    }
    match id {
        0x01110000 => FN_LEFT,
        0x01130000 => FN_RIGHT,
        0x01120000 => FN_MIDDLE,
        0x01140005 => FN_BACKWARD,
        0x01150004 => FN_FORWARD,
        0x01160000 => FN_DISABLE,
        0x01180000 => FN_SCROLL_UP,
        0x01190000 => FN_SCROLL_DOWN,
        0x08AA0000 => FN_DPI_CYCLE,
        0x08AB0000 => FN_DPI_UP,
        0x08AC0000 => FN_DPI_DOWN,
        0x08A20000 => FN_DISABLE,
        0x04210000 => 0x0400_0021,
        0x04220000 => 0x0400_0022,
        0x04230000 => 0x0400_0023,
        0x04240000 => 0x0400_0024,
        0x04250000 => 0x0400_0025,
        0x04260000 => 0x0400_0026,
        0x04270000 => 0x0400_0027,
        0x04280000 => 0x0400_0028,
        0x04290000 => 0x0400_0029,
        0x042A0000 => 0x0400_002A,
        0x042B0000 => 0x0400_0031,
        0x042C0000 => FN_DISABLE,
        0x042D0000 => 0x0400_0030,
        0x042E0000 => 0x0400_0039,
        0x042F0000 => 0x0400_0029,
        0x04300000 => 0x0400_002A,
        0x06430000 => 0x0600_0051,
        0x06440000 => 0x0600_0052,
        0x06450000 => 0x0600_0054,
        0x06460000 => 0x0600_0056,
        0x06470000 => 0x0600_0057,
        0x06480000 => 0x0600_0055,
        0x06490000 => 0x0600_005A,
        0x064A0000 => 0x0600_0043,
        0x064B0000 => 0x0600_0048,
        other => other,
    }
}

/// Display name of an LED effect id.
pub fn effect_name(e: u8) -> &'static str {
    match e {
        0 => "关闭",
        1 => "常亮",
        2 => "呼吸",
        3 => "彩虹",
        4 => "反应",
        5 => "流光",
        6 => "多彩",
        _ => "双色",
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ActKind {
    KeyDown,
    KeyUp,
    MouseDown,
    MouseUp,
    Delay,
}

impl ActKind {
    pub fn from_u8(v: u8) -> ActKind {
        match v {
            0 => ActKind::KeyDown,
            1 => ActKind::KeyUp,
            2 => ActKind::MouseDown,
            3 => ActKind::MouseUp,
            _ => ActKind::Delay,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Action {
    pub kind: ActKind,
    pub code: u16,
    pub delay: u16,
    pub vk_name: String,
}

#[derive(Clone, PartialEq)]
pub struct Macro {
    pub id: u16,
    pub name: String,
    pub actions: Vec<Action>,
    /// Macro buffer slot 0..=9; the wire buffer id is `slot + 1`.
    pub slot: u8,
    /// Repeat count (bits 16..23 of the macro key hardware code).
    pub repeat: u8,
    /// Trigger mode: 0 = cycle `repeat` times, 1 = while held, 2 = until key press.
    pub trigger: u8,
}

#[derive(Clone, PartialEq)]
pub struct Settings {
    pub dpi: [u16; 5],
    pub dpi_count: u8,
    pub dpi_active: u8,
    pub dpi_colors: [[u8; 3]; 5],
    pub led_effect: u8,
    pub led_bright: u8,
    pub led_speed: u8,
    pub led_color: [u8; 3],
    pub led_secondary: [u8; 3],
    pub zone_logo: bool,
    pub zone_side: bool,
    pub keys: [u32; 6],
    pub rate: u16,
    pub debounce: u8,
    pub lod: u8,
    pub ripple: bool,
    pub angle_snap: bool,
    pub motion_sync: bool,
    pub efficiency: bool,
    pub sleep_min: u8,
    pub light_off_move: bool,
    pub wakeup: bool,
    pub macros: Vec<Macro>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            dpi: [800, 1600, 3200, 6400, 12000],
            dpi_count: 5,
            dpi_active: 1,
            dpi_colors: DEFAULT_DPI_COLORS,
            led_effect: 1,
            led_bright: 8,
            led_speed: 3,
            led_color: [0, 169, 224],
            led_secondary: [140, 60, 255],
            zone_logo: true,
            zone_side: true,
            keys: [
                FN_LEFT,
                FN_RIGHT,
                FN_MIDDLE,
                FN_BACKWARD,
                FN_FORWARD,
                FN_DPI_CYCLE,
            ],
            rate: 1000,
            debounce: 4,
            lod: 1,
            ripple: true,
            angle_snap: true,
            motion_sync: true,
            efficiency: false,
            sleep_min: 10,
            light_off_move: false,
            wakeup: true,
            macros: (1..=10)
                .map(|i| Macro {
                    id: i,
                    name: format!("宏 {}", i),
                    slot: i as u8 - 1,
                    actions: Vec::new(),
                    repeat: 1,
                    trigger: 0,
                })
                .collect(),
        }
    }
}

// ---------- persistence (INI, %APPDATA%\AZZOR\settings.ini) ----------

fn settings_path() -> String {
    format!("{}\\{}", fileio::app_data_dir(APP_NAME), SETTINGS_FILE)
}

pub fn save(s: &Settings) {
    fileio::ensure_dir(&fileio::app_data_dir(APP_NAME));
    let mut ini = Ini::new();
    ini.set("meta", "version", "2");
    ini.set("dpi", "count", s.dpi_count.to_string());
    ini.set("dpi", "active", s.dpi_active.to_string());
    for i in 0..5 {
        let c = s.dpi_colors[i];
        ini.set(
            "dpi",
            &format!("stage{}", i),
            format!("{},{},{},{}", s.dpi[i], c[0], c[1], c[2]),
        );
    }
    ini.set("led", "effect", s.led_effect.to_string());
    ini.set("led", "bright", s.led_bright.to_string());
    ini.set("led", "speed", s.led_speed.to_string());
    ini.set("led", "color", join_rgb(s.led_color));
    ini.set("led", "secondary", join_rgb(s.led_secondary));
    ini.set("led", "logo", (s.zone_logo as u8).to_string());
    ini.set("led", "side", (s.zone_side as u8).to_string());
    for (i, key) in s.keys.iter().enumerate() {
        ini.set("keys", &format!("k{}", i), key.to_string());
    }
    ini.set("device", "rate", s.rate.to_string());
    ini.set("device", "debounce", s.debounce.to_string());
    ini.set("device", "lod", s.lod.to_string());
    ini.set("device", "ripple", (s.ripple as u8).to_string());
    ini.set("device", "snap", (s.angle_snap as u8).to_string());
    ini.set("device", "sync", (s.motion_sync as u8).to_string());
    ini.set("device", "efficiency", (s.efficiency as u8).to_string());
    ini.set("device", "sleep", s.sleep_min.to_string());
    ini.set(
        "device",
        "lightoffmove",
        (s.light_off_move as u8).to_string(),
    );
    ini.set("device", "wakeup", (s.wakeup as u8).to_string());
    ini.set("macros", "count", s.macros.len().to_string());
    for (i, m) in s.macros.iter().enumerate() {
        ini.set("macros", &format!("m{}id", i), m.id.to_string());
        ini.set("macros", &format!("m{}name", i), m.name.clone());
        ini.set("macros", &format!("m{}slot", i), m.slot.to_string());
        ini.set("macros", &format!("m{}repeat", i), m.repeat.to_string());
        ini.set("macros", &format!("m{}trigger", i), m.trigger.to_string());
        let acts: Vec<String> = m
            .actions
            .iter()
            .map(|a| {
                format!(
                    "{}:{}:{}:{}",
                    a.kind as u8,
                    a.code,
                    a.delay,
                    a.vk_name.replace(':', " ")
                )
            })
            .collect();
        ini.set("macros", &format!("m{}acts", i), acts.join("|"));
    }
    fileio::write_text(&settings_path(), &ini.render());
}

fn join_rgb(c: [u8; 3]) -> String {
    format!("{},{},{}", c[0], c[1], c[2])
}

fn parse_actions(v: &str) -> Vec<Action> {
    let mut acts = Vec::new();
    for part in v.split('|') {
        let f: Vec<&str> = part.split(':').collect();
        if f.len() >= 4 {
            acts.push(Action {
                kind: ActKind::from_u8(f[0].parse::<u8>().unwrap_or(4)),
                code: f[1].parse().unwrap_or(0),
                delay: f[2].parse().unwrap_or(0),
                vk_name: f[3].to_string(),
            });
        }
    }
    acts
}

pub fn load() -> Settings {
    match fileio::read_text(&settings_path()) {
        Some(t) => load_from_text(&t),
        None => Settings::default(),
    }
}

/// Parses persisted settings and migrates v1 files written before the stock
/// DPI palette and 200–12000 range were restored.
pub fn load_from_text(txt: &str) -> Settings {
    const LEGACY_DPI_COLORS: [[u8; 3]; 5] = [
        [0, 169, 224],
        [46, 204, 143],
        [255, 196, 61],
        [255, 107, 107],
        [167, 108, 255],
    ];
    let mut s = Settings::default();
    let ini = Ini::parse(txt);
    s.dpi_count = ini.num("dpi", "count", 5).clamp(1, 5) as u8;
    s.dpi_active = ini
        .num("dpi", "active", 1)
        .clamp(0, i64::from(s.dpi_count) - 1) as u8;
    for i in 0..5 {
        if let Some(v) = ini.get("dpi", &format!("stage{}", i)) {
            let p = parse_u16_list(v);
            if !p.is_empty() {
                s.dpi[i] = dpi_round(p[0]);
            }
            if p.len() >= 4 {
                s.dpi_colors[i] = [p[1] as u8, p[2] as u8, p[3] as u8];
            }
        }
    }
    if ini.num("meta", "version", 1) < 2 && s.dpi_colors == LEGACY_DPI_COLORS {
        s.dpi_colors = DEFAULT_DPI_COLORS;
    }
    s.led_effect = ini.num("led", "effect", 1) as u8;
    s.led_bright = ini.num("led", "bright", 8) as u8;
    s.led_speed = ini.num("led", "speed", 3) as u8;
    s.led_color = ini.color("led", "color", [0, 169, 224]);
    s.led_secondary = ini.color("led", "secondary", [140, 60, 255]);
    s.zone_logo = ini.num("led", "logo", 1) != 0;
    s.zone_side = ini.num("led", "side", 1) != 0;
    for (i, slot) in s.keys.iter_mut().enumerate() {
        if let Some(x) = ini
            .get("keys", &format!("k{}", i))
            .and_then(|v| v.parse::<u32>().ok())
        {
            *slot = migrate_old_fn(x);
        }
    }
    s.rate = ini.num("device", "rate", 1000) as u16;
    s.debounce = ini.num("device", "debounce", 4) as u8;
    s.lod = ini.num("device", "lod", 1) as u8;
    s.ripple = ini.num("device", "ripple", 1) != 0;
    s.angle_snap = ini.num("device", "snap", 1) != 0;
    s.motion_sync = ini.num("device", "sync", 1) != 0;
    s.efficiency = ini.num("device", "efficiency", 0) != 0;
    s.sleep_min = ini.num("device", "sleep", 10) as u8;
    s.light_off_move = ini.num("device", "lightoffmove", 0) != 0;
    s.wakeup = ini.num("device", "wakeup", 1) != 0;
    let mc = ini.num("macros", "count", 4) as usize;
    if mc > 0 {
        let mut ms: Vec<Macro> = Vec::new();
        for i in 0..mc.min(10) {
            let id = ini.num("macros", &format!("m{}id", i), i as i64 + 1) as u16;
            let name = ini
                .get("macros", &format!("m{}name", i))
                .unwrap_or("宏")
                .to_string();
            let slot = ini.num("macros", &format!("m{}slot", i), i as i64) as u8;
            let actions = ini
                .get("macros", &format!("m{}acts", i))
                .map(parse_actions)
                .unwrap_or_default();
            let repeat = ini.num("macros", &format!("m{}repeat", i), 1).clamp(1, 255) as u8;
            let trigger = ini.num("macros", &format!("m{}trigger", i), 0).clamp(0, 2) as u8;
            ms.push(Macro {
                id,
                name,
                slot,
                actions,
                repeat,
                trigger,
            });
        }
        s.macros = ms;
    }
    s
}
