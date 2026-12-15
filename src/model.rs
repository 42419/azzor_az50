//! Settings model, key-function catalogue, persistence.
use crate::sys::*;
use core::ffi::c_void;

pub const VID: u16 = 0x088D;
pub const PID_WIRED: u16 = 0x052E;
pub const PID_WIRELESS: u16 = 0x052F;
pub const IDENTIFY: [u8; 4] = [0x4D, 0x31, 0x35, 0x36]; // "M156"

pub const DPI_MIN: u16 = 100;
pub const DPI_MAX: u16 = 26000;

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
    KeyFn { id: 0x01110000, group: G_MOUSE, name: "左键", en: "Left click" },
    KeyFn { id: 0x01130000, group: G_MOUSE, name: "右键", en: "Right click" },
    KeyFn { id: 0x01120000, group: G_MOUSE, name: "中键", en: "Middle click" },
    KeyFn { id: 0x01140005, group: G_MOUSE, name: "后退", en: "Back" },
    KeyFn { id: 0x01150004, group: G_MOUSE, name: "前进", en: "Forward" },
    KeyFn { id: 0x01160000, group: G_MOUSE, name: "双击", en: "Double click" },
    KeyFn { id: 0x01180000, group: G_MOUSE, name: "向上滚动", en: "Scroll up" },
    KeyFn { id: 0x01190000, group: G_MOUSE, name: "向下滚动", en: "Scroll down" },
    KeyFn { id: 0x08AA0000, group: G_DPI, name: "DPI 循环切换", en: "DPI cycle" },
    KeyFn { id: 0x08AB0000, group: G_DPI, name: "DPI 增加", en: "DPI up" },
    KeyFn { id: 0x08AC0000, group: G_DPI, name: "DPI 降低", en: "DPI down" },
    KeyFn { id: 0x04210000, group: G_MEDIA, name: "媒体播放器", en: "Media player" },
    KeyFn { id: 0x04220000, group: G_MEDIA, name: "播放 / 暂停", en: "Play / Pause" },
    KeyFn { id: 0x04230000, group: G_MEDIA, name: "停止", en: "Stop" },
    KeyFn { id: 0x04240000, group: G_MEDIA, name: "上一曲", en: "Previous track" },
    KeyFn { id: 0x04250000, group: G_MEDIA, name: "下一曲", en: "Next track" },
    KeyFn { id: 0x04260000, group: G_MEDIA, name: "音量 +", en: "Volume up" },
    KeyFn { id: 0x04270000, group: G_MEDIA, name: "音量 −", en: "Volume down" },
    KeyFn { id: 0x04280000, group: G_MEDIA, name: "静音", en: "Mute" },
    KeyFn { id: 0x04290000, group: G_MEDIA, name: "主页", en: "Browser home" },
    KeyFn { id: 0x042A0000, group: G_MEDIA, name: "资源管理器", en: "Explorer" },
    KeyFn { id: 0x042B0000, group: G_MEDIA, name: "计算器", en: "Calculator" },
    KeyFn { id: 0x042C0000, group: G_MEDIA, name: "任务视图", en: "Task view" },
    KeyFn { id: 0x042D0000, group: G_MEDIA, name: "邮件", en: "Mail" },
    KeyFn { id: 0x042E0000, group: G_MEDIA, name: "收藏夹", en: "Favorites" },
    KeyFn { id: 0x042F0000, group: G_MEDIA, name: "亮度 +", en: "Brightness up" },
    KeyFn { id: 0x04300000, group: G_MEDIA, name: "亮度 −", en: "Brightness down" },
    KeyFn { id: 0x06430000, group: G_ADV, name: "关闭窗口", en: "Close window" },
    KeyFn { id: 0x06440000, group: G_ADV, name: "锁定电脑", en: "Lock PC" },
    KeyFn { id: 0x06450000, group: G_ADV, name: "运行程序", en: "Run" },
    KeyFn { id: 0x06460000, group: G_ADV, name: "放大", en: "Zoom in" },
    KeyFn { id: 0x06470000, group: G_ADV, name: "缩小", en: "Zoom out" },
    KeyFn { id: 0x06480000, group: G_ADV, name: "显示桌面", en: "Show desktop" },
    KeyFn { id: 0x06490000, group: G_ADV, name: "切换窗口", en: "Alt+Tab" },
    KeyFn { id: 0x064A0000, group: G_ADV, name: "撤销", en: "Undo" },
    KeyFn { id: 0x064B0000, group: G_ADV, name: "保存", en: "Save" },
    KeyFn { id: 0x064D0000, group: G_ADV, name: "锁定窗口", en: "Lock window" },
    KeyFn { id: 0x064E0000, group: G_ADV, name: "全部锁定", en: "Lock all" },
    KeyFn { id: 0x08A20000, group: G_DISABLE, name: "禁用", en: "Disabled" },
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

pub fn fn_of(id: u32) -> Option<&'static KeyFn> { FN_TABLE.iter().find(|f| f.id == id) }

pub fn fn_label(id: u32, macros: &[Macro]) -> String {
    if id >> 24 == 5 {
        let mid = (id >> 16) & 0xFF;
        if let Some(m) = macros.iter().find(|m| m.id as u32 == mid) {
            return format!("宏 · {}", m.name);
        }
        return "宏（空）".into();
    }
    fn_of(id).map(|f| f.name.to_string()).unwrap_or_else(|| format!("未知 0x{:08X}", id))
}

#[derive(Clone, Copy, PartialEq)]
pub enum ActKind { KeyDown, KeyUp, MouseDown, MouseUp, Delay }

#[derive(Clone)]
pub struct Action {
    pub kind: ActKind,
    pub code: u16,
    pub delay: u16,
    pub vk_name: String,
}

#[derive(Clone)]
pub struct Macro {
    pub id: u16,
    pub name: String,
    pub actions: Vec<Action>,
    pub slot: u8,
}

pub struct Settings {
    pub dpi: [u16; 5],
    pub dpi_count: u8,
    pub dpi_active: u8,
    pub dpi_colors: [[u8; 3]; 5],
    pub dpi_color_on: bool,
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
    pub macros: Vec<Macro>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            dpi: [800, 1600, 3200, 6400, 12000],
            dpi_count: 5,
            dpi_active: 1,
            dpi_colors: [[0, 169, 224], [46, 204, 143], [255, 196, 61], [255, 107, 107], [167, 108, 255]],
            dpi_color_on: true,
            led_effect: 1,
            led_bright: 8,
            led_speed: 3,
            led_color: [0, 169, 224],
            led_secondary: [140, 60, 255],
            zone_logo: true,
            zone_side: true,
            keys: [0x01110000, 0x01130000, 0x01120000, 0x01140005, 0x01150004, 0x08AA0000],
            rate: 1000,
            debounce: 4,
            lod: 1,
            ripple: true,
            angle_snap: true,
            motion_sync: true,
            efficiency: false,
            sleep_min: 10,
            macros: (1..=10).map(|i| Macro {
                id: i, name: format!("宏 {}", i), slot: i as u8 - 1, actions: Vec::new(),
            }).collect(),
        }
    }
}

impl Settings {
    pub fn dpi_for(&self, idx: usize) -> u16 { self.dpi[idx.min(4)] }
}

// ---------- persistence (INI, %APPDATA%\AZZOR\settings.ini) ----------
pub fn app_dir() -> String {
    unsafe {
        let mut buf = [0u16; 512];
        let n = GetEnvironmentVariableW(wide("APPDATA").as_ptr(), buf.as_mut_ptr(), 512);
        let base = if n == 0 { ".".to_string() } else { String::from_utf16_lossy(&buf[..n as usize]) };
        format!("{}\\AZZOR", base)
    }
}

pub fn ensure_dir(p: &str) {
    unsafe {
        let a = GetFileAttributesW(wide(p).as_ptr());
        if a == 0xFFFFFFFF { CreateDirectoryW(wide(p).as_ptr(), core::ptr::null_mut()); }
    }
}

fn file_path() -> String { format!("{}\\settings.ini", app_dir()) }

pub fn write_text(path: &str, data: &str) -> bool {
    unsafe {
        let h = CreateFileW(wide(path).as_ptr(), GENERIC_WRITE, 0, core::ptr::null_mut(), 2, 0, core::ptr::null_mut());
        if h == INVALID_HANDLE_VALUE { return false; }
        let mut written = 0u32;
        let bytes = data.as_bytes();
        let ok = WriteFile(h, bytes.as_ptr() as *const c_void, bytes.len() as u32, &mut written, core::ptr::null_mut()) != 0;
        CloseHandle(h);
        ok
    }
}

pub fn read_text(path: &str) -> Option<String> {
    unsafe {
        let h = CreateFileW(wide(path).as_ptr(), GENERIC_READ, 1, core::ptr::null_mut(), OPEN_EXISTING, 0, core::ptr::null_mut());
        if h == INVALID_HANDLE_VALUE { return None; }
        let mut out = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let mut got = 0u32;
            if ReadFile(h, buf.as_mut_ptr() as *mut c_void, 4096, &mut got, core::ptr::null_mut()) == 0 { break; }
            if got == 0 { break; }
            out.extend_from_slice(&buf[..got as usize]);
        }
        CloseHandle(h);
        Some(String::from_utf8_lossy(&out).to_string())
    }
}

pub fn save(s: &Settings) {
    ensure_dir(&app_dir());
    let mut o = String::new();
    o.push_str("[dpi]\n");
    o.push_str(&format!("count={}\nactive={}\n", s.dpi_count, s.dpi_active));
    for i in 0..5 {
        o.push_str(&format!("stage{}={},{},{},{}\n", i, s.dpi[i], s.dpi_colors[i][0], s.dpi_colors[i][1], s.dpi_colors[i][2]));
    }
    o.push_str(&format!("coloron={}\n", s.dpi_color_on as u8));
    o.push_str("[led]\n");
    o.push_str(&format!("effect={}\nbright={}\nspeed={}\ncolor={},{},{}\nsecondary={},{},{}\nlogo={}\nside={}\n",
        s.led_effect, s.led_bright, s.led_speed, s.led_color[0], s.led_color[1], s.led_color[2],
        s.led_secondary[0], s.led_secondary[1], s.led_secondary[2], s.zone_logo as u8, s.zone_side as u8));
    o.push_str("[keys]\n");
    for i in 0..6 { o.push_str(&format!("k{}={}\n", i, s.keys[i])); }
    o.push_str("[device]\n");
    o.push_str(&format!("rate={}\ndebounce={}\nlod={}\nripple={}\nsnap={}\nsync={}\nefficiency={}\nsleep={}\n",
        s.rate, s.debounce, s.lod, s.ripple as u8, s.angle_snap as u8, s.motion_sync as u8, s.efficiency as u8, s.sleep_min));
    o.push_str("[macros]\n");
    o.push_str(&format!("count={}\n", s.macros.len()));
    for (i, m) in s.macros.iter().enumerate() {
        o.push_str(&format!("m{}id={}\nm{}name={}\nm{}slot={}\n", i, m.id, i, m.name, i, m.slot));
        let acts: Vec<String> = m.actions.iter().map(|a| format!("{}:{}:{}:{}", a.kind as u8, a.code, a.delay, a.vk_name.replace(':', " "))).collect();
        o.push_str(&format!("m{}acts={}\n", i, acts.join("|")));
    }
    write_text(&file_path(), &o);
}

fn parse_map(txt: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for line in txt.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('[') || line.starts_with(';') { continue; }
        if let Some(eq) = line.find('=') {
            v.push((line[..eq].trim().to_lowercase(), line[eq + 1..].trim().to_string()));
        }
    }
    v
}
fn get<'a>(m: &'a [(String, String)], k: &str) -> Option<&'a str> {
    m.iter().find(|(a, _)| a == k).map(|(_, b)| b.as_str())
}
fn num(m: &[(String, String)], k: &str, d: i64) -> i64 {
    get(m, k).and_then(|v| v.parse::<i64>().ok()).unwrap_or(d)
}
fn triple(m: &[(String, String)], k: &str, d: [u8; 3]) -> [u8; 3] {
    if let Some(v) = get(m, k) {
        let p: Vec<u8> = v.split(',').filter_map(|s| s.trim().parse::<u8>().ok()).collect();
        if p.len() == 3 { return [p[0], p[1], p[2]]; }
    }
    d
}

pub fn load() -> Settings {
    let mut s = Settings::default();
    let txt = match read_text(&file_path()) { Some(t) => t, None => return s };
    let m = parse_map(&txt);
    s.dpi_count = num(&m, "count", 5) as u8;
    s.dpi_active = num(&m, "active", 1) as u8;
    for i in 0..5 {
        if let Some(v) = get(&m, &format!("stage{}", i)) {
            let p: Vec<u16> = v.split(',').filter_map(|x| x.trim().parse::<u16>().ok()).collect();
            if p.len() >= 1 { s.dpi[i] = p[0]; }
            if p.len() >= 4 { s.dpi_colors[i] = [p[1] as u8, p[2] as u8, p[3] as u8]; }
        }
    }
    s.dpi_color_on = num(&m, "coloron", 1) != 0;
    s.led_effect = num(&m, "effect", 1) as u8;
    s.led_bright = num(&m, "bright", 8) as u8;
    s.led_speed = num(&m, "speed", 3) as u8;
    s.led_color = triple(&m, "color", [0, 169, 224]);
    s.led_secondary = triple(&m, "secondary", [140, 60, 255]);
    s.zone_logo = num(&m, "logo", 1) != 0;
    s.zone_side = num(&m, "side", 1) != 0;
    for i in 0..6 {
        if let Some(v) = get(&m, &format!("k{}", i)) { if let Ok(x) = v.parse::<u32>() { s.keys[i] = x; } }
    }
    s.rate = num(&m, "rate", 1000) as u16;
    s.debounce = num(&m, "debounce", 4) as u8;
    s.lod = num(&m, "lod", 1) as u8;
    s.ripple = num(&m, "ripple", 1) != 0;
    s.angle_snap = num(&m, "snap", 1) != 0;
    s.motion_sync = num(&m, "sync", 1) != 0;
    s.efficiency = num(&m, "efficiency", 0) != 0;
    s.sleep_min = num(&m, "sleep", 10) as u8;
    let mc = num(&m, "count", 4) as usize;
    if mc > 0 {
        let mut ms: Vec<Macro> = Vec::new();
        for i in 0..mc.min(10) {
            let id = num(&m, &format!("m{}id", i), i as i64 + 1) as u16;
            let name = get(&m, &format!("m{}name", i)).unwrap_or("宏").to_string();
            let slot = num(&m, &format!("m{}slot", i), i as i64) as u8;
            let mut acts = Vec::new();
            if let Some(v) = get(&m, &format!("m{}acts", i)) {
                for part in v.split('|') {
                    let f: Vec<&str> = part.split(':').collect();
                    if f.len() >= 4 {
                        let kind = match f[0].parse::<u8>().unwrap_or(0) {
                            0 => ActKind::KeyDown, 1 => ActKind::KeyUp, 2 => ActKind::MouseDown, 3 => ActKind::MouseUp, _ => ActKind::Delay,
                        };
                        acts.push(Action { kind, code: f[1].parse().unwrap_or(0), delay: f[2].parse().unwrap_or(0), vk_name: f[3].to_string() });
                    }
                }
            }
            ms.push(Macro { id, name, slot, actions: acts });
        }
        s.macros = ms;
    }
    s
}
