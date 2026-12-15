//! Window chrome: sidebar navigation, header bar, toast and modal dialog.

use super::*;
use crate::device::pct_battery;

impl App {
    pub(crate) fn draw_sidebar(&mut self, r: Rect) {
        self.c.fill(r, self.th.panel);
        self.c.fill(Rect::new(r.right() - 1, r.y, 1, r.h), self.th.line);
        let pad = self.px(20.0);
        let mut y = r.y + self.px(26.0);
        // logo
        self.c.text(self.f.h1, "AZZOR", r.x + pad, y, self.th.text);
        let cx0 = r.right() - pad - self.px(42.0);
        self.c.fill_round(
            Rect::new(cx0, y + self.px(8.0), self.px(42.0), self.px(19.0)),
            self.px(7.0),
            self.th.accent_dim,
        );
        self.c.text_c(self.f.tiny, "AZ50", cx0 + self.px(21.0), y + self.px(12.0), self.th.accent);
        y += self.px(34.0);
        self.c.text(self.f.tiny, "无线游戏鼠标 · 配置工具", r.x + pad, y, self.th.text_mute);
        y += self.px(34.0);

        for (i, (p, name, en)) in NAV.iter().enumerate() {
            let item = Rect::new(r.x + self.px(12.0), y, r.w - self.px(24.0), self.px(44.0));
            let id = 1000 + i as u32;
            let hovered = self.hit(item);
            if hovered {
                self.hot = id;
            }
            let sel = self.page == *p;
            if sel {
                self.c.fill_round(item, self.px(10.0), self.th.card_hi);
                self.c.fill_round(
                    Rect::new(item.x, item.y + self.px(11.0), self.px(3.0), item.h - self.px(22.0)),
                    self.px(2.0),
                    self.th.accent,
                );
            } else if hovered {
                self.c.fill_round(item, self.px(10.0), blend(self.th.panel, self.th.card, 0.6));
            }
            let ix = item.x + self.px(18.0);
            self.nav_icon(*p, ix + self.px(9.0), item.cy(), if sel { self.th.accent } else { self.th.text_dim });
            self.c.text(
                self.f.body,
                name,
                ix + self.px(30.0),
                item.cy() - self.px(9.0),
                if sel { self.th.text } else { self.th.text_dim },
            );
            self.c.text_r(
                self.f.tiny,
                en,
                item.right() - self.px(14.0),
                item.cy() - self.px(7.0),
                if sel { self.th.accent } else { blend(self.th.text_mute, self.th.panel, 0.35) },
            );
            if hovered && self.clicked {
                self.page = *p;
            }
            y += self.px(46.0);
        }

        // connection + battery status card
        let card = Rect::new(r.x + self.px(12.0), r.bottom() - self.px(108.0), r.w - self.px(24.0), self.px(92.0));
        self.panel(card, 12.0);
        let connected = self.link.is_connected();
        let dot = if connected { self.th.ok } else { self.th.danger };
        self.c.ellipse(card.x + self.px(18.0), card.y + self.px(24.0), self.px(4.0), self.px(4.0), dot);
        if connected {
            self.c.glow(
                card.x + self.px(18.0),
                card.y + self.px(24.0),
                self.px(10.0),
                dot,
                self.th.card,
                0.9,
            );
        }
        self.c.text(
            self.f.small,
            if connected { "已连接" } else { "未连接" },
            card.x + self.px(30.0),
            card.y + self.px(16.0),
            self.th.text,
        );
        let sub = if connected {
            if self.link.wired {
                "USB 有线".to_string()
            } else {
                "2.4G 无线".to_string()
            }
        } else {
            self.link.last_error.clone()
        };
        self.c.text_clipped(
            self.f.tiny,
            &sub,
            Rect::new(card.x + self.px(14.0), card.y + self.px(38.0), card.w - self.px(28.0), self.px(16.0)),
            self.th.text_mute,
            DT_LEFT,
        );
        if self.hit(card) {
            self.hot = 1700;
        }
        if self.hit(card) && self.clicked && !connected && self.link.connect() {
            self.toast("设备已连接");
        }
        if connected {
            let bat = self.link.info.as_ref().map(pct_battery).unwrap_or(0);
            let bx = card.x + self.px(16.0);
            let by = card.y + self.px(64.0);
            let bw = card.w - self.px(80.0);
            self.c.fill_round(Rect::new(bx, by, bw, self.px(6.0)), self.px(3.0), self.th.line);
            let fw = (bw as f32 * (bat as f32 / 100.0)) as i32;
            let bc = if bat > 30 {
                self.th.ok
            } else if bat > 10 {
                self.th.warn
            } else {
                self.th.danger
            };
            if fw > 3 {
                self.c.fill_round(Rect::new(bx, by, fw, self.px(6.0)), self.px(3.0), bc);
            }
            self.c.text_r(
                self.f.tiny,
                &format!("{}%", bat),
                card.right() - self.px(14.0),
                card.y + self.px(58.0),
                self.th.text_dim,
            );
        }
    }

    fn nav_icon(&mut self, p: Page, cx: i32, cy: i32, col: u32) {
        let s = self.px(7.0);
        match p {
            Page::Device => {
                // mouse silhouette
                let b = Rect::new(cx - s + 1, cy - s - 1, s * 2 - 2, s * 2 + 2);
                self.c.fill_round(b, s, col);
                self.c.fill(
                    Rect::new(cx - s + 3, cy - s + 3, (s * 2 - 6).max(2), 1),
                    blend(col, rgb(0, 0, 0), 0.45),
                );
                self.c.fill(Rect::new(cx - 1, cy - s, 2, s), self.th.panel);
            }
            Page::Dpi => {
                for r in [s - 1, s / 2] {
                    self.c.stroke_round(Rect::new(cx - r, cy - r, r * 2, r * 2), r, col, 2);
                }
                self.c.fill(Rect::new(cx - 1, cy - 1, 2, 2), col);
            }
            Page::Lighting => {
                self.c.stroke_round(Rect::new(cx - s + 2, cy - s + 1, s * 2 - 4, s * 2 - 4), s, col, 2);
                for i in 0..4 {
                    let (dx, dy) = [(0, -1), (0, 1), (-1, 0), (1, 0)][i];
                    self.c.line(cx + dx * (s - 1), cy + dy * (s - 1), cx + dx * (s + 1), cy + dy * (s + 1), col, 2);
                }
                self.c.ellipse(cx, cy, 2, 2, col);
            }
            Page::Buttons => {
                self.c.stroke_round(Rect::new(cx - s + 2, cy - s, s * 2 - 4, s * 2 + 1), self.px(4.0), col, 2);
                self.c.fill(Rect::new(cx - 1, cy - s + 3, 2, s - 3), col);
                self.c.ellipse(cx, cy + s / 2, 2, 2, col);
            }
            Page::Macros => {
                for i in 0..3 {
                    let y = cy - s + i * (s - 1) + 1;
                    self.c.ellipse(cx - s + 2, y, 2, 2, col);
                    self.c.fill_round(Rect::new(cx - s + 6, y - 1, s * 2 - 6, 2), 1, col);
                }
            }
            Page::Advanced => {
                for i in 0..2 {
                    let y = cy - s / 2 + i * s;
                    self.c.fill_round(Rect::new(cx - s, y - 1, s * 2, 2), 1, col);
                    let kx = if i == 0 { cx + s / 2 } else { cx - s / 2 };
                    self.c.ellipse(kx, y, 3, 3, col);
                }
            }
        }
    }

    pub(crate) fn draw_header(&mut self, r: Rect) {
        self.c.fill(r, self.th.bg);
        let pad = self.px(28.0);
        let (title, sub) = match self.page {
            Page::Device => ("设备概览", "实时状态、固件与电量"),
            Page::Dpi => ("灵敏度 DPI", "5 档可调，200 – 12000 DPI"),
            Page::Lighting => ("灯效", "灯效模式、速度与颜色"),
            Page::Buttons => ("按键功能", "点击鼠标图示中的按键进行自定义"),
            Page::Macros => ("宏编辑器", "录制并下发按键序列到鼠标"),
            Page::Advanced => ("高级设置", "回报率、去抖、静默高度等"),
        };
        self.c.text(self.f.h1, title, r.x + pad, r.y + self.px(24.0), self.th.text);
        self.c.text(self.f.small, sub, r.x + pad, r.y + self.px(58.0), self.th.text_mute);

        let bw = self.px(108.0);
        let bh = self.px(38.0);
        let apply = Rect::new(r.right() - pad - bw, r.y + self.px(24.0), bw, bh);
        let reset = Rect::new(apply.x - self.px(12.0) - bw, apply.y, bw, bh);
        if self.button_style(10, reset, "恢复默认", false, true) {
            self.confirm_reset = true;
        }
        if self.button_style(11, apply, "应用到鼠标", true, self.link.is_connected()) {
            let ok = self.link.apply_all(&self.s);
            save(&self.s);
            if ok {
                self.toast("已应用到鼠标");
            } else {
                self.toast("部分设置下发失败");
            }
        }
    }

    pub(crate) fn draw_toast(&mut self) {
        if let Some((msg, t0)) = self.toast.clone() {
            let now = unsafe { GetTickCount64() };
            if now - t0 > 2600 {
                self.toast = None;
                return;
            }
            let a = ((now - t0) as f32 / 300.0).min(1.0) * ((2600.0 - (now - t0) as f32) / 400.0).min(1.0);
            let w = self.c.text_w(self.f.body, &msg) + self.px(44.0);
            let r = Rect::new((self.c.w - w) / 2, self.c.h - self.px(76.0), w, self.px(44.0));
            let bg = blend(self.th.card, rgb(0, 0, 0), 1.0 - a * 0.0);
            self.c.fill_round(r, self.px(22.0), bg);
            self.c.stroke_round(r, self.px(22.0), self.th.line_hi, 1);
            self.c.text_c(self.f.body, &msg, r.cx(), r.y + self.px(13.0), self.th.text);
        }
    }

    pub(crate) fn draw_reset_dialog(&mut self) {
        self.c.fill(Rect::new(0, 0, self.c.w, self.c.h), rgb(4, 6, 9));
        let w = self.px(420.0);
        let h = self.px(196.0);
        let r = Rect::new((self.c.w - w) / 2, (self.c.h - h) / 2, w, h);
        self.c.fill_round(r, self.px(CARD_RADIUS), self.th.card);
        self.c.stroke_round(r, self.px(CARD_RADIUS), self.th.line_hi, 1);
        self.c.text(self.f.h2, "恢复默认设置？", r.x + self.px(26.0), r.y + self.px(26.0), self.th.text);
        self.c.text(
            self.f.small,
            "本机配置将恢复为出厂值，并可同步写入鼠标。",
            r.x + self.px(26.0),
            r.y + self.px(58.0),
            self.th.text_mute,
        );
        let bw = (r.w - self.px(52.0) - self.px(12.0)) / 2;
        let b1 = Rect::new(r.x + self.px(26.0), r.bottom() - self.px(62.0), bw, self.px(38.0));
        let b2 = Rect::new(b1.right() + self.px(12.0), b1.y, bw, self.px(38.0));
        if self.button_style(1600, b1, "取消", false, true) {
            self.confirm_reset = false;
        }
        if self.button_style(1601, b2, "确认恢复", true, true) {
            self.s = Settings::default();
            save(&self.s);
            if self.link.is_connected() {
                self.link.reset();
                let _ = self.link.apply_all(&self.s);
            }
            self.confirm_reset = false;
            self.toast("已恢复默认设置");
        }
    }
}