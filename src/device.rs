//! High-level device control built on the reversed protocol.
//!
//! `Link` owns the open HID handle and exposes one method per settings group;
//! the pure payload encoders are associated functions so the self-test can
//! check them without hardware attached.

use crate::hid::{Device, DeviceRef, Info};
use crate::model::*;

const LOG_LIMIT: usize = 120;

pub struct Link {
    pub dev: Option<Device>,
    pub info: Option<Info>,
    pub last_error: String,
    pub log: Vec<String>,
    pub wired: bool,
}

impl Link {
    pub fn new() -> Link {
        Link {
            dev: None,
            info: None,
            last_error: String::new(),
            log: Vec::new(),
            wired: true,
        }
    }

    pub fn connect(&mut self) -> bool {
        self.disconnect();
        let all = Device::enumerate();
        let mut cands: Vec<DeviceRef> = all
            .iter()
            .filter(|d| d.vid == VID && (d.pid == PID_WIRED || d.pid == PID_WIRELESS))
            .cloned()
            .collect();
        self.push_log(format!(
            "HID 枚举: 共 {} 个接口, 匹配 VID {:04X}/PID {:04X}·{:04X} 的 {} 个",
            all.len(),
            VID,
            PID_WIRED,
            PID_WIRELESS,
            cands.len()
        ));
        for d in &all {
            let mark = if d.vid == VID && (d.pid == PID_WIRED || d.pid == PID_WIRELESS) {
                "*"
            } else {
                " "
            };
            self.push_log(format!("{mark} {} {}", d.path, d.describe()));
        }
        if cands.is_empty() {
            self.last_error = if all.is_empty() {
                "未枚举到任何 HID 接口".into()
            } else {
                format!(
                    "未找到设备（VID 088D / PID 052E·052F），枚举到 {} 个其他 HID 接口",
                    all.len()
                )
            };
            return false;
        }
        // Prefer the vendor-defined collection with a 33-byte report, then
        // other interfaces sharing the same VID/PID; wired before wireless.
        cands.sort_by_key(|d| {
            let (vendor, reports) = d.interface_rank();
            let wired = if d.pid == PID_WIRED { 0 } else { 1 };
            (vendor, reports, wired)
        });
        for cand in cands {
            if let Some(mut dev) = Device::open(&cand.path) {
                if let Some(info) = dev.handshake(IDENTIFY) {
                    self.push_log(format!(
                        "connected {} pid={:04X} transport={:?} identify={:02X?}",
                        cand.path, cand.pid, dev.transport, info.identify
                    ));
                    self.wired = cand.pid == PID_WIRED;
                    self.dev = Some(dev);
                    self.info = Some(info);
                    self.last_error.clear();
                    return true;
                }
                self.push_log(format!("握手失败: {}", cand.path));
                dev.close();
            } else {
                self.push_log(format!("打开接口失败: {}", cand.path));
            }
        }
        self.last_error = "设备已找到但握手失败".into();
        false
    }

    pub fn disconnect(&mut self) {
        if let Some(d) = self.dev.as_mut() {
            d.close();
        }
        self.dev = None;
        self.info = None;
    }

    pub fn is_connected(&self) -> bool {
        self.dev.is_some()
    }

    pub fn refresh(&mut self) {
        if let Some(d) = self.dev.as_mut() {
            match d.sync_info() {
                Some(i) => {
                    self.info = Some(i);
                }
                None => {
                    self.disconnect();
                    self.last_error = "连接已断开".into();
                }
            }
        }
    }

    /// Appends to the in-memory communication log, keeping it bounded.
    fn push_log(&mut self, line: String) {
        if self.log.len() >= LOG_LIMIT {
            self.log.remove(0);
        }
        self.log.push(line);
    }

    fn cmd(&mut self, name: &str, c: u8, sub: u8, param: u8, p: &[u8]) -> bool {
        let result = match self.dev.as_mut() {
            Some(d) => d.transact(c, sub, param, p),
            None => return false,
        };
        match result {
            Ok(r) => {
                self.push_log(format!("{} cmd=0x{:02X} ok ({}B)", name, c, r.len()));
                true
            }
            Err(e) => {
                self.push_log(format!("{} cmd=0x{:02X} ERR {}", name, c, e));
                self.last_error = format!("{} 失败 (code {})", name, e);
                false
            }
        }
    }

    pub fn apply_all(&mut self, s: &Settings) -> bool {
        let mut ok = true;
        // Stock order (CDevDM::ApplySetting): keys first (macro payloads are
        // uploaded on demand before the key that references them), then DPI,
        // stage colours, lighting, polling rate, debounce, power options,
        // sensor toggles and finally LOD.
        for (i, key) in s.keys.iter().enumerate() {
            ok &= self.set_key(i as u8, *key, &s.macros);
        }
        ok &= self.set_dpi(s);
        ok &= self.set_dpi_colors(s);
        ok &= self.set_led(s);
        ok &= self.set_rate(s.rate);
        ok &= self.set_debounce(s.debounce);
        ok &= self.set_sleep(s.sleep_min, s.light_off_move);
        ok &= self.set_wakeup(s.wakeup);
        ok &= self.set_bool(0x10, s.ripple, "涟漪");
        ok &= self.set_bool(0x11, s.angle_snap, "直线修正");
        ok &= self.set_bool(0x12, s.motion_sync, "运动同步");
        ok &= self.set_bool(0x13, s.efficiency, "省电模式");
        ok &= self.set_lod(s.lod);
        ok
    }

    /// Applies exactly one logical setting group using only its wire command.
    pub fn apply_item(&mut self, item: SettingItem, s: &Settings) -> bool {
        match item {
            SettingItem::Dpi => self.set_dpi(s),
            SettingItem::DpiColors => self.set_dpi_colors(s),
            SettingItem::Led => self.set_led(s),
            SettingItem::Key(i) => match s.keys.get(i as usize) {
                Some(&func) => self.set_key(i, func, &s.macros),
                None => false,
            },
            SettingItem::Macro(i) => match s.macros.get(i as usize) {
                Some(m) => self.write_macro(m),
                None => false,
            },
            SettingItem::Rate => self.set_rate(s.rate),
            SettingItem::Debounce => self.set_debounce(s.debounce),
            SettingItem::Lod => self.set_lod(s.lod),
            SettingItem::Ripple => self.set_bool(0x10, s.ripple, "涟漪"),
            SettingItem::AngleSnap => self.set_bool(0x11, s.angle_snap, "直线修正"),
            SettingItem::MotionSync => self.set_bool(0x12, s.motion_sync, "运动同步"),
            SettingItem::Efficiency => self.set_bool(0x13, s.efficiency, "省电模式"),
            SettingItem::Sleep => self.set_sleep(s.sleep_min, s.light_off_move),
            SettingItem::Wakeup => self.set_wakeup(s.wakeup),
        }
    }

    /// Sensor id reported by the device, defaulting to the AZ50's stock 0x3311.
    pub fn sensor_id(&self) -> u16 {
        self.info
            .as_ref()
            .map(|i| i.sensor)
            .filter(|&s| s != 0)
            .unwrap_or(SENSOR_DEFAULT)
    }

    pub fn dpi_payload(s: &Settings) -> Vec<u8> {
        Self::dpi_payload_for(s, SENSOR_DEFAULT)
    }

    /// Command `0x05` payload: `[active<<4 | count, mask, code0..code4]`.
    /// Each stage carries the sensor lookup code, never the raw DPI number.
    pub fn dpi_payload_for(s: &Settings, sensor: u16) -> Vec<u8> {
        let n = s.dpi_count.clamp(1, 5);
        let active = s.dpi_active.min(n - 1);
        let mut p = vec![0u8; 18];
        p[0] = ((active + 1) << 4) | (n & 0x0F);
        p[1] = if n >= 8 { 0xFF } else { (1u16 << n) as u8 - 1 };
        for i in 0..n as usize {
            let code = dpi_hw_code_for(sensor, s.dpi[i]);
            p[2 + i * 2] = (code & 0xFF) as u8;
            p[2 + i * 2 + 1] = (code >> 8) as u8;
        }
        p
    }

    pub fn set_dpi(&mut self, s: &Settings) -> bool {
        let sensor = self.sensor_id();
        let p = Self::dpi_payload_for(s, sensor);
        self.cmd("DPI", 0x05, 1, 0, &p)
    }

    pub fn dpi_color_payload(s: &Settings) -> Vec<u8> {
        // The stock firmware fills only the active stage colours and leaves
        // the remaining slots zeroed (payload is always 24 bytes).
        let mut p = vec![0u8; 24];
        let n = s.dpi_count.clamp(1, 5) as usize;
        for i in 0..n {
            let c = s.dpi_colors[i.min(4)];
            p[i * 3] = c[0];
            p[i * 3 + 1] = c[1];
            p[i * 3 + 2] = c[2];
        }
        p
    }

    pub fn set_dpi_colors(&mut self, s: &Settings) -> bool {
        let p = Self::dpi_color_payload(s);
        self.cmd("DPI 颜色", 0x06, 1, 0, &p)
    }

    /// Encodes a lighting command exactly like the stock driver:
    /// `[mode, (speed << 4) | on, args...]`. The argument block depends on
    /// the mode (1 = flag byte, 2 = colour count + colours, 3 = single
    /// colour, 4/5 = none, 6 = seven fixed colours, 7 = two colours).
    pub fn led_payload(s: &Settings) -> Vec<u8> {
        let sp = s.led_speed.min(15);
        let on = if s.led_effect == 0 { 0 } else { 1 };
        let cols: [[u8; 3]; 7] = [
            [255, 0, 0],
            [255, 128, 0],
            [255, 255, 0],
            [0, 255, 0],
            [0, 160, 255],
            [80, 80, 255],
            [200, 0, 255],
        ];
        let mut p: Vec<u8> = vec![s.led_effect, (sp << 4) | on];
        match s.led_effect {
            1 => p.push(0),
            2 => {
                p.push(1);
                p.extend_from_slice(&s.led_color);
            }
            3 => p.extend_from_slice(&s.led_color),
            4 | 5 => {}
            6 => {
                for c in cols {
                    p.extend_from_slice(&c);
                }
            }
            7 => {
                p.extend_from_slice(&s.led_color);
                p.extend_from_slice(&s.led_secondary);
            }
            _ => {}
        }
        p
    }

    pub fn set_led(&mut self, s: &Settings) -> bool {
        let p = Self::led_payload(s);
        self.cmd("灯效", 0x08, 1, 0, &p)
    }

    pub fn rate_byte(rate: u16) -> Option<u8> {
        match rate {
            125 => Some(8),
            250 => Some(4),
            500 => Some(2),
            1000 => Some(1),
            2000 => Some(0x10),
            4000 => Some(0x20),
            _ => None,
        }
    }

    pub fn set_rate(&mut self, rate: u16) -> bool {
        match Self::rate_byte(rate) {
            Some(b) => self.cmd("回报率", 0x07, 1, 0, &[b]),
            None => {
                self.push_log(format!("SetRate: invalid rate {}", rate));
                false
            }
        }
    }

    /// Debounce is offered as 4..=20 ms in even steps, like the stock UI.
    pub fn debounce_byte(ms: u8) -> u8 {
        let clamped = ms.clamp(4, 20);
        4 + (clamped - 4) / 2 * 2
    }

    pub fn set_debounce(&mut self, ms: u8) -> bool {
        self.cmd("去抖", 0x0A, 1, 0, &[Self::debounce_byte(ms)])
    }
    pub fn lod_payload(lod: u8) -> [u8; 2] {
        [lod.clamp(1, 3) + 1, 0]
    }

    pub fn set_lod(&mut self, lod: u8) -> bool {
        self.cmd("静默高度", 0x09, 1, 0, &Self::lod_payload(lod))
    }
    pub fn set_bool(&mut self, c: u8, on: bool, name: &str) -> bool {
        self.cmd(name, c, 1, 0, &[on as u8])
    }
    pub fn sleep_payload(min: u8, light_off_move: bool) -> [u8; 2] {
        [min, light_off_move as u8]
    }
    pub fn set_sleep(&mut self, min: u8, light_off_move: bool) -> bool {
        self.cmd(
            "休眠",
            0x0B,
            1,
            0,
            &Self::sleep_payload(min, light_off_move),
        )
    }
    pub fn set_wakeup(&mut self, on: bool) -> bool {
        self.cmd("移动唤醒", 0x0C, 1, 0, &[on as u8])
    }

    /// `CDevSprime::SetKey` payload: matrix index (0-based) followed by the
    /// 24-bit hardware code in little endian order.
    pub fn key_payload(idx: u8, hw: u32) -> Vec<u8> {
        vec![
            idx,
            (hw & 0xFF) as u8,
            ((hw >> 8) & 0xFF) as u8,
            ((hw >> 16) & 0xFF) as u8,
        ]
    }

    /// Sends one key binding. Macro keys upload their macro first, matching
    /// the stock flow, then bind using the allocated buffer id.
    pub fn set_key(&mut self, idx: u8, func: u32, macros: &[Macro]) -> bool {
        if let Some(mid) = macro_id_of(func) {
            if let Some(m) = macros.iter().find(|m| m.id == mid) {
                if !m.actions.is_empty() && !self.write_macro(m) {
                    return false;
                }
            }
        }
        let hw = match key_hw_value(func, macros) {
            Some(v) => v,
            None => {
                self.push_log(format!(
                    "SetKey: function 0x{:08X} has no hardware code",
                    func
                ));
                self.last_error = format!("按键 {} 不支持该功能", idx + 1);
                return false;
            }
        };
        self.cmd("按键", 0x04, 1, 0, &Self::key_payload(idx, hw))
    }

    pub fn reset(&mut self) -> bool {
        self.cmd("恢复出厂", 0x0F, 1, 0, &[0xFF])
    }

    /// Encodes macro actions into the stock 3-byte-per-action wire form.
    /// Returns an empty vector when no action can be encoded; callers must
    /// skip the upload in that case (the stock driver never sends an empty
    /// macro payload).
    pub fn macro_buffer(m: &Macro) -> Vec<u8> {
        crate::macro_codec::encode_macro(m)
    }

    /// `CDevSprime::WriteMacroData` → `AccessData`: the payload is
    /// `[buffer_id] + encoded actions` split into 26-byte packets, sent as
    /// command 0x0E with `sub` = packet count (low nibble) and `param` =
    /// packet index (high nibble).
    pub fn macro_packets(m: &Macro) -> Vec<Vec<u8>> {
        let body = Self::macro_buffer(m);
        if body.is_empty() {
            return Vec::new();
        }
        let mut data = vec![(m.slot + 1) & 0x0F];
        data.extend_from_slice(&body);
        data.chunks(26).map(|c| c.to_vec()).collect()
    }

    pub fn write_macro(&mut self, m: &Macro) -> bool {
        let pkts = Self::macro_packets(m);
        if pkts.is_empty() {
            self.push_log(format!("宏 {}: 没有可编码的动作，已跳过写入", m.slot + 1));
            self.last_error = "宏内容为空或包含不支持的按键".into();
            return false;
        }
        let total = (pkts.len() & 0x0F) as u8;
        for (i, pkt) in pkts.iter().enumerate() {
            if !self.cmd(
                &format!("宏数据[{}]", m.slot + 1),
                0x0E,
                total,
                (i & 0x0F) as u8,
                pkt,
            ) {
                return false;
            }
        }
        true
    }
}

pub fn pct_battery(info: &Info) -> u8 {
    if info.power > 100 {
        100
    } else {
        info.power
    }
}
