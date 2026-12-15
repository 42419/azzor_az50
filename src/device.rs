//! High-level device control built on the reversed protocol.
//!
//! `Link` owns the open HID handle and exposes one method per settings group;
//! the pure payload encoders are associated functions so the self-test can
//! check them without hardware attached.

pub use crate::hid::Transport;
use crate::hid::{Device, DeviceRef, Info};
use crate::model::*;

const LOG_LIMIT: usize = 120;

pub struct Link {
    pub dev: Option<Device>,
    pub info: Option<Info>,
    pub last_error: String,
    pub log: Vec<String>,
    pub wired: bool,
    led_var: u8,
}

impl Link {
    pub fn new() -> Link {
        Link { dev: None, info: None, last_error: String::new(), log: Vec::new(), wired: true, led_var: 0 }
    }

    pub fn connect(&mut self) -> bool {
        self.disconnect();
        let mut cands: Vec<DeviceRef> = Device::enumerate()
            .into_iter()
            .filter(|d| d.vid == VID && (d.pid == PID_WIRED || d.pid == PID_WIRELESS))
            .collect();
        if cands.is_empty() {
            self.last_error = "未找到设备（VID 088D / PID 052E·052F）".into();
            return false;
        }
        // prefer wireless (larger PID) then wired
        cands.sort_by_key(|d| if d.pid == PID_WIRELESS { 0 } else { 1 });
        for cand in cands {
            if let Some(mut dev) = Device::open(&cand.path) {
                if let Some(info) = dev.handshake(IDENTIFY) {
                    self.push_log(format!(
                        "connected {} pid={:04X} transport={:?}",
                        cand.path, cand.pid, dev.transport
                    ));
                    self.wired = cand.pid == PID_WIRED;
                    self.dev = Some(dev);
                    self.info = Some(info);
                    self.last_error.clear();
                    return true;
                }
                dev.close();
            }
        }
        self.last_error = "设备已找到但握手失败".into();
        false
    }

    pub fn disconnect(&mut self) {
        if let Some(d) = self.dev.as_mut() { d.close(); }
        self.dev = None;
        self.info = None;
    }

    pub fn is_connected(&self) -> bool { self.dev.is_some() }

    pub fn refresh(&mut self) {
        if let Some(d) = self.dev.as_mut() {
            match d.sync_info() {
                Some(i) => { self.info = Some(i); }
                None => { self.disconnect(); self.last_error = "连接已断开".into(); }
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
        ok &= self.set_dpi(s);
        ok &= self.set_dpi_colors(s);
        ok &= self.set_led(s, 0);
        if s.zone_side { self.set_led(s, 1); }
        ok &= self.set_rate(s.rate);
        ok &= self.set_debounce(s.debounce);
        ok &= self.set_lod(s.lod);
        ok &= self.set_bool(0x10, s.ripple, "涟漪");
        ok &= self.set_bool(0x11, s.angle_snap, "直线修正");
        ok &= self.set_bool(0x12, s.motion_sync, "运动同步");
        ok &= self.set_bool(0x13, s.efficiency, "省电模式");
        ok &= self.set_sleep(s.sleep_min);
        for (i, key) in s.keys.iter().enumerate() {
            ok &= self.set_key(i as u8 + 1, *key);
        }
        for m in &s.macros { if !m.actions.is_empty() { self.write_macro(m); } }
        ok
    }

    pub fn dpi_payload(s: &Settings) -> Vec<u8> {
        let n = s.dpi_count.clamp(1, 5);
        let mut p = vec![0u8; 18];
        p[0] = ((s.dpi_active + 1).min(n) << 4) | (n & 0x0F);
        p[1] = if n >= 8 { 0xFF } else { (1u16 << n) as u8 - 1 };
        for i in 0..n as usize {
            let v = s.dpi[i].clamp(DPI_MIN, DPI_MAX);
            p[2 + i * 2] = (v & 0xFF) as u8;
            p[2 + i * 2 + 1] = (v >> 8) as u8;
        }
        p
    }

    pub fn set_dpi(&mut self, s: &Settings) -> bool {
        let p = Self::dpi_payload(s);
        self.cmd("DPI", 0x05, 1, 0, &p)
    }

    pub fn dpi_color_payload(s: &Settings) -> Vec<u8> {
        let mut p = vec![0u8; 24];
        for i in 0..8 {
            let c = s.dpi_colors[i.min(4)];
            p[i * 3] = c[0]; p[i * 3 + 1] = c[1]; p[i * 3 + 2] = c[2];
        }
        p
    }

    pub fn set_dpi_colors(&mut self, s: &Settings) -> bool {
        if !s.dpi_color_on { return true; }
        let p = Self::dpi_color_payload(s);
        self.cmd("DPI 颜色", 0x06, 1, 0, &p)
    }

    pub fn led_payload(s: &Settings, variant: u8) -> Vec<u8> {
        let sp = s.led_speed.min(15);
        let on = if s.led_effect == 0 { 0 } else { 1 };
        let cols: [[u8; 3]; 7] = [
            [255, 0, 0], [255, 128, 0], [255, 255, 0], [0, 255, 0],
            [0, 160, 255], [80, 80, 255], [200, 0, 255],
        ];
        let mut p: Vec<u8> = Vec::new();
        if variant == 1 {
            // A: [mode, speed<<4 | light, mode args...]
            p.push(s.led_effect);
            p.push((sp << 4) | on);
            match s.led_effect {
                1 => p.push(0),
                2 => p.push(1),
                3 => { p.extend_from_slice(&s.led_color); p.extend_from_slice(&s.led_secondary); }
                4 | 5 => {}
                6 => { p.push(7); for c in cols { p.extend_from_slice(&c); } }
                7 => { p.push(2); p.extend_from_slice(&s.led_color); p.extend_from_slice(&s.led_secondary); }
                _ => {}
            }
        } else {
            // B: [mode | speed<<4, args..., zone at 23]
            p.push((s.led_effect & 0x0F) | (sp << 4));
            match s.led_effect {
                1 => p.push(0),
                2 => p.push(1),
                3 => { p.extend_from_slice(&s.led_color); p.extend_from_slice(&s.led_secondary); }
                4 | 5 => {}
                6 => { p.push(7); for c in cols { p.extend_from_slice(&c); } }
                7 => { p.push(2); p.extend_from_slice(&s.led_color); p.extend_from_slice(&s.led_secondary); }
                _ => {}
            }
        }
        p
    }

    /// Lighting encoding is not fully pinned down by static analysis, so the
    /// first successful variant is remembered and reused.
    pub fn set_led(&mut self, s: &Settings, zone: u8) -> bool {
        let variants: &[u8] = match self.led_var {
            1 => &[1],
            2 => &[2],
            _ => &[1, 2],
        };
        for v in variants {
            let mut p = Self::led_payload(s, *v);
            if p.len() > 26 { p.truncate(26); }
            let ok = if *v == 1 {
                self.cmd("灯效", 0x08, 1, zone, &p)
            } else {
                let mut q = p.clone();
                while q.len() < 23 { q.push(0); }
                q.truncate(23);
                q.push(zone);
                self.cmd("灯效", 0x08, 1, 0, &q)
            };
            if ok {
                self.led_var = *v;
                return true;
            }
        }
        false
    }

    pub fn rate_byte(rate: u16) -> u8 {
        match rate { 125 => 8, 250 => 4, 500 => 2, 1000 => 1, 2000 => 0x10, 4000 => 0x20, _ => 1 }
    }

    pub fn set_rate(&mut self, rate: u16) -> bool {
        self.cmd("回报率", 0x07, 1, 0, &[Self::rate_byte(rate)])
    }

    pub fn set_debounce(&mut self, ms: u8) -> bool { self.cmd("去抖", 0x0A, 1, 0, &[ms.min(20)]) }
    pub fn lod_payload(lod: u8) -> [u8; 2] { [lod.clamp(1, 3) + 1, 0] }

    pub fn set_lod(&mut self, lod: u8) -> bool { self.cmd("静默高度", 0x09, 1, 0, &Self::lod_payload(lod)) }
    pub fn set_bool(&mut self, c: u8, on: bool, name: &str) -> bool { self.cmd(name, c, 1, 0, &[on as u8]) }
    pub fn set_sleep(&mut self, min: u8) -> bool { self.cmd("休眠", 0x0B, 1, 0, &[min, 0]) }

    /// Key functions are stored as `类型 << 24 | 参数 << 8 | 码` and sent the same
    /// way the stock `MS.ini` writes them (`01,11` or `01,14,00,05`): type byte
    /// first, then the code, then two optional parameter bytes.
    pub fn key_payload(idx: u8, func: u32) -> Vec<u8> {
        let ty = ((func >> 24) & 0xFF) as u8;
        let code = ((func >> 16) & 0xFF) as u8;
        let param = func & 0xFFFF;
        let mut p = vec![idx, ty, code];
        if param != 0 {
            p.push((param >> 8) as u8);
            p.push((param & 0xFF) as u8);
        }
        p
    }

    pub fn set_key(&mut self, idx: u8, func: u32) -> bool {
        let p = Self::key_payload(idx, func);
        self.cmd("按键", 0x01, 1, 0, &p)
    }

    pub fn reset(&mut self) -> bool { self.cmd("恢复出厂", 0x0F, 0, 0, &[0xFF]) }

    /// Best-effort macro push: 48-byte header + 4-byte records (type, code, delay16).
    pub fn macro_buffer(m: &Macro) -> Vec<u8> {
        let mut buf = vec![0u8; 680];
        let n = m.actions.len().min(158);
        buf[0] = 1;
        buf[4] = (n & 0xFF) as u8;
        buf[5] = (n >> 8) as u8;
        let name: Vec<u8> = m.name.bytes().take(30).collect();
        buf[8..8 + name.len()].copy_from_slice(&name);
        for (i, a) in m.actions.iter().take(n).enumerate() {
            let o = 48 + i * 4;
            buf[o] = a.kind as u8 + 1;
            buf[o + 1] = a.code as u8;
            buf[o + 2] = a.delay as u8;
            buf[o + 3] = (a.delay >> 8) as u8;
        }
        buf
    }

    pub fn write_macro(&mut self, m: &Macro) -> bool {
        let buf = Self::macro_buffer(m);
        let mut ok = true;
        let mut off = 0usize;
        while off < buf.len() {
            let chunk = &buf[off..(off + 23).min(buf.len())];
            let mut p = vec![m.slot, (off & 0xFF) as u8, ((off >> 8) & 0xFF) as u8];
            p.extend_from_slice(chunk);
            ok &= self.cmd("宏数据", 0x0E, 1, 0, &p);
            off += chunk.len();
        }
        ok
    }
}

pub fn pct_battery(info: &Info) -> u8 {
    if info.power > 100 { 100 } else { info.power }
}
