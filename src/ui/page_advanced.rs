//! Advanced page: polling rate, sensor, algorithm toggles and device info.

use super::*;
use crate::device::Transport;

/// Polling-rate choices offered in the UI.
const RATES: [u16; 4] = [125, 250, 500, 1000];

/// Algorithm toggles: (label, description, base widget id, getter/setter index).
const ALGORITHMS: [(&str, &str); 4] = [
    ("涟漪控制", "抑制高速移动抖动"),
    ("直线修正", "自动修正水平垂直"),
    ("运动同步", "传感器与回报率同步"),
    ("省电模式", "降低功耗的轮询策略"),
];

impl App {
    pub(crate) fn page_advanced(&mut self, r: Rect) {
        let pad = self.px(PAGE_PAD);
        let gap = self.px(COL_GAP);
        let cw = (r.w - pad * 2 - gap) / 2;
        let ch = (r.h - pad * 2 - gap) / 2;
        for i in 0..4i32 {
            let card = Rect::new(
                r.x + pad + (i % 2) * (cw + gap),
                r.y + pad + (i / 2) * (ch + gap),
                cw,
                ch,
            );
            self.panel(card, CARD_RADIUS);
            match i {
                0 => self.card_polling(card),
                1 => self.card_sensor(card),
                2 => self.card_behavior(card),
                _ => self.card_about(card),
            }
        }
    }

    fn card_polling(&mut self, card: Rect) {
        self.c.text(self.f.h3, "回报率", card.x + self.px(22.0), card.y + self.px(18.0), self.th.text);
        self.c.text(
            self.f.tiny,
            "USB 轮询频率，越高越跟手，也越耗电",
            card.x + self.px(22.0),
            card.y + self.px(44.0),
            self.th.text_mute,
        );
        let bw = (card.w - self.px(44.0) - self.px(12.0)) / 2;
        for (i, o) in RATES.iter().enumerate() {
            let x = card.x + self.px(22.0) + (i as i32 % 2) * (bw + self.px(12.0));
            let y = card.y + self.px(76.0) + (i as i32 / 2) * self.px(52.0);
            if self.chip(1300 + i as u32, Rect::new(x, y, bw, self.px(40.0)), &format!("{} Hz", o), self.s.rate == *o) {
                self.s.rate = *o;
                if self.link.is_connected() {
                    self.link.set_rate(*o);
                    self.toast(&format!("回报率设为 {} Hz", o));
                }
            }
        }
        let n = card.bottom() - self.px(64.0);
        self.c.fill_round(
            Rect::new(card.x + self.px(22.0), n, card.w - self.px(44.0), self.px(44.0)),
            self.px(10.0),
            blend(self.th.card, self.th.bg, 0.55),
        );
        // Polling interval in hundredths of a millisecond, formatted without
        // float formatting (keeps 128-bit soft-float helpers out of the binary).
        let rate = self.s.rate.max(125) as u32;
        let interval_x100 = (100_000 + rate / 2) / rate;
        self.c.text(
            self.f.tiny,
            &format!(
                "当前回报间隔 {}.{:02} ms · 无线模式下高回报率更耗电",
                interval_x100 / 100,
                interval_x100 % 100
            ),
            card.x + self.px(34.0),
            n + self.px(14.0),
            self.th.text_mute,
        );
    }

    fn card_sensor(&mut self, card: Rect) {
        self.c.text(self.f.h3, "传感器", card.x + self.px(22.0), card.y + self.px(18.0), self.th.text);
        self.c.text(
            self.f.tiny,
            "按键去抖与静默高度（LOD）",
            card.x + self.px(22.0),
            card.y + self.px(44.0),
            self.th.text_mute,
        );
        let mut y = card.y + self.px(82.0);
        self.label_row(
            "去抖时间",
            &format!("{} ms", self.s.debounce),
            Rect::new(card.x + self.px(22.0), y, card.w - self.px(44.0), self.px(18.0)),
        );
        let (v, ch) = self.slider(
            1350,
            Rect::new(card.x + self.px(22.0), y + self.px(24.0), card.w - self.px(44.0), self.px(18.0)),
            self.s.debounce as f32,
            4.0,
            20.0,
            2.0,
        );
        if ch {
            self.s.debounce = v as u8;
        }
        y += self.px(76.0);
        self.c.text(self.f.small, "静默高度 (LOD)", card.x + self.px(22.0), y, self.th.text_dim);
        self.c.text(
            self.f.tiny,
            "抬起鼠标后停止追踪的高度",
            card.x + self.px(22.0),
            y + self.px(20.0),
            self.th.text_mute,
        );
        for i in 0..2 {
            let b = Rect::new(card.x + self.px(22.0) + i * self.px(82.0), y + self.px(44.0), self.px(74.0), self.px(34.0));
            if self.chip(1360 + i as u32, b, &format!("{} mm", i + 1), self.s.lod as i32 == i + 1) {
                self.s.lod = i as u8 + 1;
            }
        }
    }

    fn card_behavior(&mut self, card: Rect) {
        self.c.text(self.f.h3, "算法与省电", card.x + self.px(22.0), card.y + self.px(18.0), self.th.text);
        let mut y = card.y + self.px(52.0);
        let vals = [self.s.ripple, self.s.angle_snap, self.s.motion_sync, self.s.efficiency];
        for (i, (name, desc)) in ALGORITHMS.iter().enumerate() {
            self.c.text(self.f.body, name, card.x + self.px(22.0), y, self.th.text);
            self.c.text(self.f.tiny, desc, card.x + self.px(22.0), y + self.px(20.0), self.th.text_mute);
            let t = Rect::new(card.right() - self.px(74.0), y + self.px(4.0), self.px(44.0), self.px(22.0));
            if self.toggle(1400 + i as u32, t, vals[i]) {
                match i {
                    0 => self.s.ripple = !self.s.ripple,
                    1 => self.s.angle_snap = !self.s.angle_snap,
                    2 => self.s.motion_sync = !self.s.motion_sync,
                    _ => self.s.efficiency = !self.s.efficiency,
                }
            }
            y += self.px(50.0);
        }
    }

    fn card_about(&mut self, card: Rect) {
        self.c.text(self.f.h3, "设备与固件", card.x + self.px(22.0), card.y + self.px(18.0), self.th.text);
        let mut y = card.y + self.px(54.0);
        let info = self.link.info.clone();
        let pid = if self.link.wired { PID_WIRED } else { PID_WIRELESS };
        let firmware = info
            .as_ref()
            .map(|i| format!("v{}.{}", i.fw >> 8, i.fw & 0xFF))
            .unwrap_or_else(|| "—".into());
        let identify = info
            .as_ref()
            .map(|i| String::from_utf8_lossy(&i.identify).trim_end_matches('\0').to_string())
            .unwrap_or_else(|| "—".into());
        let transport = match self.link.dev.as_ref().map(|d| d.transport) {
            Some(Transport::Feature) => "Feature Report",
            Some(Transport::Interrupt) => "Interrupt Pipe",
            None => "—",
        };
        let rows = [
            ("设备", "AZZOR AZ50 无线鼠标".to_string()),
            ("VID / PID", format!("088D / {:04X}", pid)),
            ("固件", firmware),
            ("标识", identify),
            ("通道", transport.to_string()),
        ];
        for (k, v) in rows.iter() {
            self.c.text(self.f.small, k, card.x + self.px(22.0), y, self.th.text_mute);
            self.c.text_r(self.f.small, v, card.right() - self.px(22.0), y, self.th.text);
            y += self.px(28.0);
        }
        let b = Rect::new(card.x + self.px(22.0), card.bottom() - self.px(52.0), card.w - self.px(44.0), self.px(34.0));
        if self.button_style(1500, b, "查看通信日志", false, true) {
            self.log_open = !self.log_open;
        }
        if self.log_open {
            let lr = Rect::new(card.x + self.px(12.0), card.y + self.px(56.0), card.w - self.px(24.0), card.h - self.px(120.0));
            self.c.fill_round(lr, self.px(8.0), rgb(8, 10, 13));
            let old = self.c.clip_to(lr);
            let mut yy = lr.y + self.px(6.0);
            for line in self.link.log.iter().rev().take(12) {
                self.c.text(self.f.tiny, line, lr.x + self.px(8.0), yy, self.th.text_mute);
                yy += self.px(14.0);
            }
            self.c.restore_clip(old);
        }
    }
}