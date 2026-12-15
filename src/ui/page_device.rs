//! Device overview page: mouse preview, live status tiles, config summary.

use super::*;
use crate::device::pct_battery;

impl App {
    pub(crate) fn page_device(&mut self, r: Rect) {
        let gap = self.px(COL_GAP);
        let left_w = (r.w as f32 * 0.52) as i32;
        let (left, right) = self.columns(r, left_w);

        self.panel(left, CARD_RADIUS);
        self.draw_mouse(
            Rect::new(left.x, left.y + self.px(20.0), left.w, left.h - self.px(40.0)),
            false,
            Some(self.sel_key),
            true,
        );

        let info = self.link.info.as_ref();
        let battery = info.map(|i| format!("{}%", pct_battery(i))).unwrap_or_else(|| "—".into());
        let power = match info {
            None => "未读取".to_string(),
            Some(i) if i.charging != 0 => "充电中".to_string(),
            Some(_) => "电池供电".to_string(),
        };
        let connection = if self.link.is_connected() {
            if self.link.wired { "USB 有线" } else { "2.4G 无线" }
        } else {
            "—"
        };
        let polling = if self.link.is_connected() {
            format!("轮询 {} Hz", self.s.rate)
        } else {
            "—".to_string()
        };
        let firmware = info
            .map(|i| format!("v{}.{}", i.fw >> 8, i.fw & 0xFF))
            .unwrap_or_else(|| "—".into());
        let stats: [(&str, String, String); 4] = [
            ("电量", battery, power),
            ("连接", connection.into(), polling),
            ("固件", firmware, String::from("AZ50 / 0x3311")),
            (
                "当前 DPI",
                format!("{}", self.s.dpi[self.s.dpi_active.min(4) as usize]),
                String::from("档位 1 – 5"),
            ),
        ];
        let cw = (right.w - gap) / 2;
        let chh = self.px(104.0);
        for (i, (t, v, sub)) in stats.iter().enumerate() {
            let x = right.x + (i as i32 % 2) * (cw + gap);
            let y = right.y + (i as i32 / 2) * (chh + gap);
            let card = Rect::new(x, y, cw, chh);
            self.panel(card, 14.0);
            self.c.text(self.f.tiny, t, card.x + self.px(18.0), card.y + self.px(16.0), self.th.text_mute);
            self.c.text_clipped(
                self.f.num_big,
                v,
                Rect::new(card.x + self.px(16.0), card.y + self.px(34.0), card.w - self.px(28.0), self.px(40.0)),
                self.th.text,
                DT_LEFT,
            );
            self.c.text_clipped(
                self.f.tiny,
                sub,
                Rect::new(card.x + self.px(16.0), card.y + self.px(78.0), card.w - self.px(28.0), self.px(16.0)),
                self.th.text_mute,
                DT_LEFT,
            );
        }

        let mut y = right.y + chh * 2 + gap * 2;
        let card = Rect::new(right.x, y, right.w, right.bottom() - y);
        self.panel(card, 14.0);
        self.c.text(self.f.h3, "当前配置", card.x + self.px(20.0), card.y + self.px(18.0), self.th.text);
        y = card.y + self.px(52.0);
        let customized = self
            .s
            .keys
            .iter()
            .filter(|k| **k != FN_LEFT && **k != FN_RIGHT)
            .count();
        let rows = [
            ("DPI 档位", format!("{} / 5 档 · 当前第 {} 档", self.s.dpi_count, self.s.dpi_active + 1)),
            ("灯效", format!("{} · 速度 {}", effect_name(self.s.led_effect), self.s.led_speed)),
            ("回报率", format!("{} Hz", self.s.rate)),
            ("去抖 / 静默高度", format!("{} ms / {} mm", self.s.debounce, self.s.lod)),
            ("自定义按键", format!("{}/6", customized)),
        ];
        for (k, v) in rows.iter() {
            self.c.text(self.f.small, k, card.x + self.px(20.0), y, self.th.text_mute);
            self.c.text_r(self.f.small, v, card.right() - self.px(20.0), y, self.th.text);
            y += self.px(30.0);
        }
        let tip = Rect::new(card.x + self.px(20.0), y + self.px(14.0), card.w - self.px(40.0), self.px(74.0));
        self.c.fill_round(tip, self.px(10.0), blend(self.th.card, self.th.bg, 0.55));
        self.c.text(self.f.tiny, "使用提示", tip.x + self.px(16.0), tip.y + self.px(12.0), self.th.text_dim);
        self.c.text_clipped(
            self.f.tiny,
            "滚轮后方的 DPI 键在已启用档位间循环。",
            Rect::new(tip.x + self.px(16.0), tip.y + self.px(32.0), tip.w - self.px(32.0), self.px(16.0)),
            self.th.text_mute,
            DT_LEFT,
        );
        self.c.text_clipped(
            self.f.tiny,
            "点右上角「应用到鼠标」写入设备，并保存到本机。",
            Rect::new(tip.x + self.px(16.0), tip.y + self.px(50.0), tip.w - self.px(32.0), self.px(16.0)),
            self.th.text_mute,
            DT_LEFT,
        );
        let btn = Rect::new(tip.x, tip.bottom() + self.px(16.0), self.px(112.0), self.px(34.0));
        let connect_label = if self.link.is_connected() { "重新读取" } else { "连接设备" };
        if self.button_style(1710, btn, connect_label, false, true) {
            if self.link.connect() {
                self.link.refresh();
                self.toast("设备已连接");
            } else {
                self.toast("未找到设备，请检查接收器或数据线");
            }
        }
        let btn2 = Rect::new(btn.right() + self.px(10.0), btn.y, self.px(112.0), self.px(34.0));
        if self.button_style(1711, btn2, "恢复出厂", false, true) {
            self.confirm_reset = true;
        }
    }
}