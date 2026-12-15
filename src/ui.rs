//! Immediate-mode UI.
use crate::asset::MOUSE_PNG;
use crate::bitmap::Bitmap;
use crate::device::*;
use crate::draw::*;
use crate::model::*;
use crate::sys::*;
use crate::theme::Theme;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page { Device, Dpi, Lighting, Buttons, Macros, Advanced }

pub const NAV: &[(Page, &str, &str)] = &[
    (Page::Device, "设备", "DEVICE"),
    (Page::Dpi, "DPI", "SENSITIVITY"),
    (Page::Lighting, "灯效", "LIGHTING"),
    (Page::Buttons, "按键", "BUTTONS"),
    (Page::Macros, "宏", "MACROS"),
    (Page::Advanced, "高级", "ADVANCED"),
];

pub struct App {
    pub th: Theme,
    pub f: Fonts,
    pub dpi: f32,
    pub page: Page,
    pub link: Link,
    pub s: Settings,
    pub mouse: (i32, i32),
    pub down: bool,
    pub clicked: bool,
    pub wheel: i32,
    pub hot: u32,
    pub active: u32,
    pub drag: u32,
    pub sel_key: usize,
    pub sel_macro: usize,
    pub scroll_buttons: i32,
    pub scroll_macros: i32,
    pub toast: Option<(String, u64)>,
    pub confirm_reset: bool,
    pub capturing: bool,
    pub anim: f32,
    pub log_open: bool,
    pub dirty: bool,
    pub last_apply: u64,
    pub c: Canvas,
    pub sel_dpi_color: usize,
    pub repaint: bool,
    pub clicks: u32,
    pub paints: u32,
    pub mouse_img: Option<Bitmap>,
}

impl App {
    pub fn new(dpi: f32) -> App {
        App {
            th: Theme::dark(),
            f: make_fonts(dpi),
            dpi,
            page: Page::Device,
            link: Link::new(),
            s: load(),
            mouse: (0, 0),
            down: false,
            clicked: false,
            wheel: 0,
            hot: 0,
            active: 0,
            drag: 0,
            sel_key: 5,
            sel_macro: 0,
            scroll_buttons: 0,
            scroll_macros: 0,
            toast: None,
            confirm_reset: false,
            capturing: false,
            anim: 0.0,
            log_open: false,
            dirty: false,
            last_apply: 0,
            c: Canvas::new(core::ptr::null_mut(), 1, 1, dpi),
            sel_dpi_color: 0,
            repaint: false,
            clicks: 0,
            paints: 0,
            mouse_img: Bitmap::from_png(MOUSE_PNG),
        }
    }
    pub fn px(&self, v: f32) -> i32 { (v * self.dpi).round() as i32 }

    pub fn toast(&mut self, s: &str) {
        unsafe { self.toast = Some((s.to_string(), GetTickCount64())); }
    }

    // ---------- primitives ----------
    fn hit(&self, r: Rect) -> bool { r.contains(self.mouse) }

    fn button_style(&mut self, id: u32, r: Rect, label: &str, primary: bool, enabled: bool) -> bool {
        let hovered = enabled && self.hit(r);
        if hovered { self.hot = id; }
        let pressed = self.active == id && hovered;
        let inv = 1.0 / self.dpi;
        let bg = if !enabled {
            self.th.card
        } else if primary {
            if pressed { blend(self.th.accent, rgb(0, 0, 0), 0.25) }
            else if hovered { blend(self.th.accent, rgb(255, 255, 255), 0.12) }
            else { self.th.accent }
        } else if pressed { self.th.card_hi }
        else if hovered { blend(self.th.card_hi, self.th.line_hi, 0.5) }
        else { self.th.card };
        let fg = if !enabled { self.th.text_mute } else if primary { self.th.accent_text } else { self.th.text };
        self.c.fill_round(r, self.px(9.0), bg);
        if !primary && enabled { self.c.stroke_round(r, self.px(9.0), if hovered { self.th.line_hi } else { self.th.line }, 1); }
        let fh = self.c.text_h(self.f.h3);
        self.c.text_c(self.f.h3, label, r.cx(), r.y + (r.h - fh * 4 / 5) / 2 - 1, fg);
        let _ = inv;
        hovered && self.clicked
    }

    fn chip(&mut self, id: u32, r: Rect, label: &str, selected: bool) -> bool {
        let hovered = self.hit(r);
        if hovered { self.hot = id; }
        let bg = if selected { self.th.accent_dim } else if hovered { self.th.card_hi } else { self.th.card };
        let fg = if selected { self.th.text } else if hovered { self.th.text } else { self.th.text_dim };
        self.c.fill_round(r, self.px(8.0), bg);
        if selected { self.c.stroke_round(r, self.px(8.0), self.th.accent, 1); }
        else { self.c.stroke_round(r, self.px(8.0), self.th.line, 1); }
        let fh = self.c.text_h(self.f.small);
        self.c.text_c(self.f.small, label, r.cx(), r.y + (r.h - fh * 4 / 5) / 2 - 1, fg);
        hovered && self.clicked
    }

    fn slider(&mut self, id: u32, r: Rect, v: f32, lo: f32, hi: f32, step: f32) -> (f32, bool) {
        self.slider_tint(id, r, v, lo, hi, step, self.th.accent)
    }

    fn slider_tint(&mut self, id: u32, r: Rect, v: f32, lo: f32, hi: f32, step: f32, tint: u32) -> (f32, bool) {
        let hovered = self.hit(r);
        if hovered { self.hot = id; }
        let mut changed = false;
        let mut val = v;
        if self.active == id {
            if self.down {
                let t = ((self.mouse.0 - r.x) as f32 / r.w.max(1) as f32).clamp(0.0, 1.0);
                let nv = lo + (hi - lo) * t;
                let nv = (nv / step).round() * step;
                if (nv - v).abs() > 0.0001 { val = nv; changed = true; }
            } else { self.active = 0; self.drag = 0; }
        }
        if hovered && self.clicked {
            self.active = id;
            self.drag = id;
            let t = ((self.mouse.0 - r.x) as f32 / r.w.max(1) as f32).clamp(0.0, 1.0);
            let nv = ((lo + (hi - lo) * t) / step).round() * step;
            if (nv - v).abs() > 0.0001 { val = nv; changed = true; }
        }
        let track = Rect { x: r.x, y: r.cy() - self.px(2.0), w: r.w, h: self.px(4.0) };
        self.c.fill_round(track, self.px(2.0), self.th.line);
        let t = ((val - lo) / (hi - lo)).clamp(0.0, 1.0);
        let fillw = (r.w as f32 * t) as i32;
        if fillw > 2 {
            self.c.fill_round(Rect { x: r.x, y: track.y, w: fillw, h: track.h }, self.px(2.0), tint);
        }
        let kx = r.x + fillw;
        let kr = if hovered || self.active == id { self.px(7.5) } else { self.px(6.0) };
        self.c.ellipse(kx, r.cy(), kr + 2, kr + 2, self.th.card);
        self.c.ellipse(kx, r.cy(), kr, kr, if hovered || self.active == id { rgb(255, 255, 255) } else { self.th.text });
        (val, changed)
    }

    fn toggle(&mut self, id: u32, r: Rect, on: bool) -> bool {
        let hovered = self.hit(r);
        if hovered { self.hot = id; }
        let h = r.h;
        let knob = h - self.px(4.0);
        let bg = if on { self.th.accent } else { self.th.line_hi };
        self.c.fill_round(r, h / 2, bg);
        let kx = if on { r.x + r.w - knob - self.px(2.0) } else { r.x + self.px(2.0) };
        self.c.ellipse(kx + knob / 2, r.y + h / 2, knob / 2, knob / 2, rgb(255, 255, 255));
        hovered && self.clicked
    }

    // ---------- chrome ----------
    pub fn paint(&mut self, c: &mut Canvas) {
        self.c = *c;
        self.paints += 1;
        self.hot = 0;
        self.anim += 0.05;
        if self.anim > 1000.0 { self.anim = 0.0; }
        let w = c.w;
        let h = c.h;
        c.fill(Rect::new(0, 0, w, h), self.th.bg);
        let sb = self.px(220.0);
        let hd = self.px(86.0);
        self.draw_sidebar(Rect::new(0, 0, sb, h));
        self.draw_header(Rect::new(sb, 0, w - sb, hd));
        let content = Rect::new(sb, hd, w - sb, h - hd);
        match self.page {
            Page::Device => self.page_device(content),
            Page::Dpi => self.page_dpi(content),
            Page::Lighting => self.page_lighting(content),
            Page::Buttons => self.page_buttons(content),
            Page::Macros => self.page_macros(content),
            Page::Advanced => self.page_advanced(content),
        }
        self.draw_toast();
        if self.confirm_reset { self.draw_reset_dialog(); }
        if self.clicked || self.wheel != 0 { self.repaint = true; }
        self.clicked = false;
        self.wheel = 0;
        *c = self.c;
    }

    fn draw_sidebar(&mut self, r: Rect) {
        self.c.fill(r, self.th.panel);
        self.c.fill(Rect::new(r.right() - 1, r.y, 1, r.h), self.th.line);
        let pad = self.px(20.0);
        let mut y = r.y + self.px(26.0);
        // logo
        self.c.text(self.f.h1, "AZZOR", r.x + pad, y, self.th.text);
        let cx0 = r.right() - pad - self.px(42.0);
        self.c.fill_round(Rect::new(cx0, y + self.px(8.0), self.px(42.0), self.px(19.0)), self.px(7.0), self.th.accent_dim);
        self.c.text_c(self.f.tiny, "AZ50", cx0 + self.px(21.0), y + self.px(12.0), self.th.accent);
        y += self.px(34.0);
        self.c.text(self.f.tiny, "无线游戏鼠标 · 配置工具", r.x + pad, y, self.th.text_mute);
        y += self.px(34.0);

        for (i, (p, name, en)) in NAV.iter().enumerate() {
            let item = Rect::new(r.x + self.px(12.0), y, r.w - self.px(24.0), self.px(44.0));
            let id = 1000 + i as u32;
            let hovered = self.hit(item);
            if hovered { self.hot = id; }
            let sel = self.page == *p;
            if sel {
                self.c.fill_round(item, self.px(10.0), self.th.card_hi);
                self.c.fill_round(Rect::new(item.x, item.y + self.px(11.0), self.px(3.0), item.h - self.px(22.0)), self.px(2.0), self.th.accent);
            } else if hovered {
                self.c.fill_round(item, self.px(10.0), blend(self.th.panel, self.th.card, 0.6));
            }
            let ix = item.x + self.px(18.0);
            self.nav_icon(*p, ix + self.px(9.0), item.cy(), if sel { self.th.accent } else { self.th.text_dim });
            self.c.text(self.f.body, name, ix + self.px(30.0), item.cy() - self.px(9.0), if sel { self.th.text } else { self.th.text_dim });
            self.c.text_r(self.f.tiny, en, item.right() - self.px(14.0), item.cy() - self.px(7.0), if sel { self.th.accent } else { blend(self.th.text_mute, self.th.panel, 0.35) });
            if hovered && self.clicked { self.page = *p; }
            y += self.px(46.0);
        }

        // status card
        let card = Rect::new(r.x + self.px(12.0), r.bottom() - self.px(108.0), r.w - self.px(24.0), self.px(92.0));
        self.c.fill_round(card, self.px(12.0), self.th.card);
        self.c.stroke_round(card, self.px(12.0), self.th.line, 1);
        let connected = self.link.is_connected();
        let dot = if connected { self.th.ok } else { self.th.danger };
        self.c.ellipse(card.x + self.px(18.0), card.y + self.px(24.0), self.px(4.0), self.px(4.0), dot);
        if connected {
            self.c.glow(card.x + self.px(18.0), card.y + self.px(24.0), self.px(10.0), dot, self.th.card, 0.9);
        }
        self.c.text(self.f.small, if connected { "已连接" } else { "未连接" }, card.x + self.px(30.0), card.y + self.px(16.0), self.th.text);
        let sub = if connected {
            if self.link.wired { "USB 有线".to_string() } else { "2.4G 无线".to_string() }
        } else { self.link.last_error.clone() };
        self.c.text_clipped(self.f.tiny, &sub, Rect::new(card.x + self.px(14.0), card.y + self.px(38.0), card.w - self.px(28.0), self.px(16.0)), self.th.text_mute, DT_LEFT);
        if self.hit(card) { self.hot = 1700; }
        if self.hit(card) && self.clicked && !connected {
            if self.link.connect() { self.toast("设备已连接"); }
        }
        if connected {
            let bat = self.link.info.as_ref().map(|i| pct_battery(i)).unwrap_or(0);
            let bx = card.x + self.px(16.0);
            let by = card.y + self.px(64.0);
            let bw = card.w - self.px(80.0);
            self.c.fill_round(Rect::new(bx, by, bw, self.px(6.0)), self.px(3.0), self.th.line);
            let fw = (bw as f32 * (bat as f32 / 100.0)) as i32;
            let bc = if bat > 30 { self.th.ok } else if bat > 10 { self.th.warn } else { self.th.danger };
            if fw > 3 { self.c.fill_round(Rect::new(bx, by, fw, self.px(6.0)), self.px(3.0), bc); }
            self.c.text_r(self.f.tiny, &format!("{}%", bat), card.right() - self.px(14.0), card.y + self.px(58.0), self.th.text_dim);
        }
    }

    fn nav_icon(&mut self, p: Page, cx: i32, cy: i32, col: u32) {
        let s = self.px(7.0);
        match p {
            Page::Device => {
                // mouse silhouette
                let b = Rect::new(cx - s + 1, cy - s - 1, s * 2 - 2, s * 2 + 2);
                self.c.fill_round(b, s, col);
                let notch = blend(col, self.th.panel, 0.0);
                let _ = notch;
                self.c.fill(Rect::new(cx - s + 3, cy - s + 3, (s * 2 - 6).max(2), 1), blend(col, rgb(0, 0, 0), 0.45));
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
                    let dx = [0, 0, -1, 1][i];
                    let dy = [-1, 1, 0, 0][i];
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

    fn draw_header(&mut self, r: Rect) {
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
            self.dirty = false;
            if ok { self.toast("已应用到鼠标"); } else { self.toast("部分设置下发失败"); }
        }
    }

    fn draw_toast(&mut self) {
        if let Some((msg, t0)) = self.toast.clone() {
            let now = unsafe { GetTickCount64() };
            if now - t0 > 2600 { self.toast = None; return; }
            let a = ((now - t0) as f32 / 300.0).min(1.0) * ((2600.0 - (now - t0) as f32) / 400.0).min(1.0);
            let w = self.c.text_w(self.f.body, &msg) + self.px(44.0);
            let r = Rect::new((self.c.w - w) / 2, self.c.h - self.px(76.0), w, self.px(44.0));
            let bg = blend(self.th.card, rgb(0, 0, 0), 1.0 - a * 0.0);
            self.c.fill_round(r, self.px(22.0), bg);
            self.c.stroke_round(r, self.px(22.0), self.th.line_hi, 1);
            self.c.text_c(self.f.body, &msg, r.cx(), r.y + self.px(13.0), self.th.text);
        }
    }

    // ---------- pages ----------
    fn page_device(&mut self, r: Rect) {
        let pad = self.px(24.0);
        let gap = self.px(16.0);
        let left_w = (r.w as f32 * 0.52) as i32;
        let left = Rect::new(r.x + pad, r.y + pad, left_w, r.h - pad * 2);
        let right = Rect::new(left.right() + gap, r.y + pad, r.right() - pad - (left.right() + gap), r.h - pad * 2);

        self.c.fill_round(left, self.px(16.0), self.th.card);
        self.c.stroke_round(left, self.px(16.0), self.th.line, 1);
        self.draw_mouse(Rect::new(left.x, left.y + self.px(20.0), left.w, left.h - self.px(40.0)), false, Some(self.sel_key), true);

        let stats: [(&str, String, String); 4] = [
            (
                "电量",
                if let Some(i) = self.link.info.as_ref() { format!("{}%", pct_battery(i)) } else { String::from("—") },
                if self.link.info.is_none() { String::from("未读取") } else if self.link.info.as_ref().map(|i| i.charging).unwrap_or(0) != 0 { String::from("充电中") } else { String::from("电池供电") },
            ),
            (
                "连接",
                if self.link.is_connected() { if self.link.wired { String::from("USB 有线") } else { String::from("2.4G 无线") } } else { String::from("—") },
                if self.link.is_connected() { format!("轮询 {} Hz", self.s.rate) } else { String::from("—") },
            ),
            (
                "固件",
                self.link.info.as_ref().map(|i| format!("v{}.{}", i.fw >> 8, i.fw & 0xFF)).unwrap_or_else(|| String::from("—")),
                String::from("AZ50 / 0x3311"),
            ),
            ("当前 DPI", format!("{}", self.s.dpi[self.s.dpi_active.min(4) as usize]), String::from("档位 1 – 5")),
        ];
        let cw = (right.w - gap) / 2;
        let chh = self.px(104.0);
        for (i, (t, v, sub)) in stats.iter().enumerate() {
            let x = right.x + (i as i32 % 2) * (cw + gap);
            let y = right.y + (i as i32 / 2) * (chh + gap);
            let card = Rect::new(x, y, cw, chh);
            self.c.fill_round(card, self.px(14.0), self.th.card);
            self.c.stroke_round(card, self.px(14.0), self.th.line, 1);
            self.c.text(self.f.tiny, t, card.x + self.px(18.0), card.y + self.px(16.0), self.th.text_mute);
            self.c.text_clipped(self.f.num_big, v, Rect::new(card.x + self.px(16.0), card.y + self.px(34.0), card.w - self.px(28.0), self.px(40.0)), self.th.text, DT_LEFT);
            self.c.text_clipped(self.f.tiny, sub, Rect::new(card.x + self.px(16.0), card.y + self.px(78.0), card.w - self.px(28.0), self.px(16.0)), self.th.text_mute, DT_LEFT);
        }
        let mut y = right.y + chh * 2 + gap * 2;
        let card = Rect::new(right.x, y, right.w, right.bottom() - y);
        self.c.fill_round(card, self.px(14.0), self.th.card);
        self.c.stroke_round(card, self.px(14.0), self.th.line, 1);
        self.c.text(self.f.h3, "当前配置", card.x + self.px(20.0), card.y + self.px(18.0), self.th.text);
        y = card.y + self.px(52.0);
        let rows = [
            ("DPI 档位", format!("{} / 5 档 · 当前第 {} 档", self.s.dpi_count, self.s.dpi_active + 1)),
            ("灯效", format!("{} · 速度 {}", effect_name(self.s.led_effect), self.s.led_speed)),
            ("回报率", format!("{} Hz", self.s.rate)),
            ("去抖 / 静默高度", format!("{} ms / {} mm", self.s.debounce, self.s.lod)),
            ("自定义按键", format!("{}/6", self.s.keys.iter().filter(|k| **k != 0x01110000 && **k != 0x01130000).count())),
        ];
        for (k, v) in rows.iter() {
            self.c.text(self.f.small, k, card.x + self.px(20.0), y, self.th.text_mute);
            self.c.text_r(self.f.small, v, card.right() - self.px(20.0), y, self.th.text);
            y += self.px(30.0);
        }
        let tip = Rect::new(card.x + self.px(20.0), y + self.px(14.0), card.w - self.px(40.0), self.px(74.0));
        self.c.fill_round(tip, self.px(10.0), blend(self.th.card, self.th.bg, 0.55));
        self.c.text(self.f.tiny, "使用提示", tip.x + self.px(16.0), tip.y + self.px(12.0), self.th.text_dim);
        self.c.text_clipped(self.f.tiny, "滚轮后方的 DPI 键在已启用档位间循环。", Rect::new(tip.x + self.px(16.0), tip.y + self.px(32.0), tip.w - self.px(32.0), self.px(16.0)), self.th.text_mute, DT_LEFT);
        self.c.text_clipped(self.f.tiny, "点右上角「应用到鼠标」写入设备，并保存到本机。", Rect::new(tip.x + self.px(16.0), tip.y + self.px(50.0), tip.w - self.px(32.0), self.px(16.0)), self.th.text_mute, DT_LEFT);
        let btn = Rect::new(tip.x, tip.bottom() + self.px(16.0), self.px(112.0), self.px(34.0));
        if self.button_style(1710, btn, if self.link.is_connected() { "重新读取" } else { "连接设备" }, false, true) {
            if self.link.connect() {
                self.link.refresh();
                self.toast("设备已连接");
            } else {
                self.toast("未找到设备，请检查接收器或数据线");
            }
        }
        let btn2 = Rect::new(btn.right() + self.px(10.0), btn.y, self.px(112.0), self.px(34.0));
        if self.button_style(1711, btn2, "恢复出厂", false, true) { self.confirm_reset = true; }
        let _ = self.dirty;
    }

    fn draw_mouse(&mut self, r: Rect, interactive: bool, sel: Option<usize>, glow: bool) {
        let (iw, ih) = match self.mouse_img.as_ref() {
            Some(b) => b.size(),
            None => return,
        };
        let mut hh = r.h - self.px(44.0);
        let mut ww = (hh as f32 * iw as f32 / ih as f32) as i32;
        let max_w = r.w - self.px(44.0);
        if ww > max_w {
            ww = max_w;
            hh = (ww as f32 * ih as f32 / iw as f32) as i32;
        }
        let x = r.cx() - ww / 2;
        let y = r.cy() - hh / 2;
        let old_clip = self.c.clip_to(r);
        let lit = self.s.led_effect != 0;
        let lc = rgb(self.s.led_color[0], self.s.led_color[1], self.s.led_color[2]);
        let lc2 = rgb(self.s.led_secondary[0], self.s.led_secondary[1], self.s.led_secondary[2]);
        // soft floor shadow
        self.c.glow(x + ww / 2, y + hh + self.px(2.0), (ww as f32 * 0.30) as i32, rgb(0, 0, 0), self.th.card, 0.35);
        if glow {
            let pulse = 0.80 + 0.20 * (self.anim * 0.55).sin();
            if lit {
                self.c.glow(x + ww / 2, y + (hh as f32 * 0.62) as i32, (ww as f32 * 0.62) as i32, lc, self.th.card, 0.55 * pulse);
                self.c.glow(x + ww / 2, y + (hh as f32 * 0.55) as i32, (ww as f32 * 0.30) as i32, lc2, self.th.card, 0.30 * pulse);
            }
        }
        if let Some(b) = self.mouse_img.as_mut() {
            self.c.blit(Rect::new(x, y, ww, hh), b);
        }
        if interactive {
            // hotspot positions in image normalised coordinates
            let pts: [(f32, f32); 6] = [
                (0.235, 0.118),
                (0.700, 0.112),
                (0.505, 0.196),
                (0.105, 0.452),
                (0.105, 0.575),
                (0.512, 0.372),
            ];
            for (i, p) in pts.iter().enumerate() {
                let cx = x + (ww as f32 * p.0) as i32;
                let cy = y + (hh as f32 * p.1) as i32;
                let rr = self.px(13.0);
                let act = sel == Some(i);
                let hid = Rect::new(cx - rr, cy - rr, rr * 2, rr * 2);
                let hov = self.hit(hid);
                if hov { self.hot = 200 + i as u32; }
                let (ring, fill, fg) = if act {
                    (self.th.accent, self.th.accent, rgb(255, 255, 255))
                } else if hov {
                    (rgb(255, 255, 255), self.th.accent, rgb(255, 255, 255))
                } else {
                    (blend(self.th.bg, rgb(255, 255, 255), 0.18), blend(self.th.bg, rgb(0, 0, 0), 0.05), self.th.text_dim)
                };
                self.c.ellipse(cx, cy, rr + self.px(2.0), rr + self.px(2.0), ring);
                self.c.ellipse(cx, cy, rr, rr, fill);
                self.c.text_c(self.f.small, &format!("{}", i + 1), cx, cy - self.px(8.0), fg);
                if hov && self.clicked { self.sel_key = i; }
            }
        }
        self.c.restore_clip(old_clip);
    }

    fn page_dpi(&mut self, r: Rect) {
        let pad = self.px(24.0);
        let card = Rect::new(r.x + pad, r.y + pad, r.w - pad * 2, r.h - pad * 2);
        self.c.fill_round(card, self.px(16.0), self.th.card);
        self.c.stroke_round(card, self.px(16.0), self.th.line, 1);
        self.c.text(self.f.h3, "DPI 档位", card.x + self.px(24.0), card.y + self.px(20.0), self.th.text);
        self.c.text(self.f.small, "每一档可单独设定数值与指示颜色，滚轮下方的 DPI 键用于循环切换。", card.x + self.px(24.0), card.y + self.px(46.0), self.th.text_mute);

        let mut y = card.y + self.px(84.0);
        for i in 0..5usize {
            let row = Rect::new(card.x + self.px(16.0), y, card.w - self.px(32.0), self.px(66.0));
            let enabled = i < self.s.dpi_count as usize;
            let hov = self.hit(row);
            if hov { self.hot = 300 + i as u32; }
            self.c.fill_round(row, self.px(12.0), if hov { self.th.card_hi } else { blend(self.th.card, self.th.bg, 0.35) });
            // color dot
            let col = self.s.dpi_colors[i];
            let cc = rgb(col[0], col[1], col[2]);
            self.c.ellipse(row.x + self.px(22.0), row.cy(), self.px(8.0), self.px(8.0), if enabled { cc } else { self.th.line_hi });
            if enabled { self.c.ellipse(row.x + self.px(22.0), row.cy(), self.px(3.0), self.px(3.0), blend(cc, rgb(255, 255, 255), 0.65)); }
            self.c.text(self.f.body, &format!("档位 {}", i + 1), row.x + self.px(42.0), row.cy() - self.px(9.0), if enabled { self.th.text } else { self.th.text_mute });
            // slider
            let sl = Rect::new(row.x + self.px(126.0), row.y + self.px(14.0), row.w - self.px(126.0) - self.px(260.0), self.px(20.0));
            if enabled {
                let (v, ch) = { let id = 400 + i as u32; self.slider_tint(id, sl, self.s.dpi[i] as f32, 200.0, 12000.0, 100.0, if self.s.dpi[i] >= 200 { cc } else { self.th.accent }) };
                if ch { self.s.dpi[i] = v as u16; self.dirty = true; }
            } else {
                self.c.fill_round(Rect::new(sl.x, sl.cy() - 2, sl.w, 4), 2, self.th.line);
            }
            self.c.text_r(self.f.num, &format!("{}", self.s.dpi[i]), row.right() - self.px(190.0), row.cy() - self.px(10.0), if enabled { self.th.text } else { self.th.text_mute });
            self.c.text(self.f.tiny, "DPI", row.right() - self.px(184.0), row.cy() - self.px(7.0), self.th.text_mute);
            // active radio
            let rad = Rect::new(row.right() - self.px(114.0), row.cy() - self.px(11.0), self.px(98.0), self.px(22.0));
            let sel = self.s.dpi_active as usize == i && enabled;
            if self.chip(500 + i as u32, rad, if sel { "当前档位" } else { "设为当前" }, sel) && enabled {
                self.s.dpi_active = i as u8;
                self.dirty = true;
            }
            y += self.px(74.0);
        }

        // stage count
        let mut y2 = y + self.px(6.0);
        self.c.text(self.f.small, "启用的档位数", card.x + self.px(24.0), y2, self.th.text_mute);
        for n in 1..=5u8 {
            let b = Rect::new(card.x + self.px(150.0) + (n as i32 - 1) * self.px(54.0), y2 - self.px(6.0), self.px(44.0), self.px(28.0));
            if self.chip(600 + n as u32, b, &format!("{}", n), self.s.dpi_count == n) {
                self.s.dpi_count = n;
                if self.s.dpi_active >= n { self.s.dpi_active = n - 1; }
                self.dirty = true;
            }
        }
        let _ = y2;
        // ---- colour section ----
        let top = card.bottom() - self.px(104.0);
        self.c.fill(Rect::new(card.x + self.px(16.0), top, card.w - self.px(32.0), 1), self.th.line);
        let cy = top + self.px(20.0);
        self.c.text(self.f.small, "档位指示色", card.x + self.px(24.0), cy + self.px(4.0), self.th.text_mute);
        self.c.text(self.f.tiny, "选择档位后调整该档的灯光颜色", card.x + self.px(24.0), cy + self.px(26.0), self.th.text_mute);
        for i in 0..5usize {
            let x = card.x + self.px(180.0) + i as i32 * self.px(42.0);
            let col = self.s.dpi_colors[i];
            let c = rgb(col[0], col[1], col[2]);
            let bx = Rect::new(x, cy - self.px(6.0), self.px(32.0), self.px(32.0));
            let sel = self.sel_dpi_color == i;
            if sel { self.c.stroke_round(Rect::new(bx.x - self.px(3.0), bx.y - self.px(3.0), bx.w + self.px(6.0), bx.h + self.px(6.0)), self.px(11.0), self.th.accent, 2); }
            self.c.fill_round(bx, self.px(9.0), c);
            if self.hit(bx) { self.hot = 660 + i as u32; }
            if self.hit(bx) && self.clicked { self.sel_dpi_color = i; }
            self.c.text_c(self.f.tiny, &format!("{}", i + 1), bx.cx(), cy + self.px(34.0), if sel { self.th.text } else { self.th.text_mute });
        }
        self.dpi_color_editor(Rect::new(card.right() - self.px(300.0), cy - self.px(10.0), self.px(276.0), self.px(74.0)));
    }

    fn dpi_color_editor(&mut self, r: Rect) {
        if !self.s.dpi_color_on { return; }
        let idx = self.sel_dpi_color.min(4);
        let mut c = self.s.dpi_colors[idx];
        let mut changed = false;
        let labels = ["R", "G", "B"];
        for i in 0..3usize {
            self.c.text(self.f.tiny, labels[i], r.x, r.y + i as i32 * self.px(24.0) + self.px(5.0), self.th.text_mute);
            let sl = Rect::new(r.x + self.px(20.0), r.y + i as i32 * self.px(24.0), r.w - self.px(62.0), self.px(18.0));
            let tint = [rgb(232, 84, 92), rgb(72, 199, 116), rgb(84, 140, 240)][i];
            let (v, ch) = self.slider_tint(700 + i as u32, sl, c[i] as f32, 0.0, 255.0, 1.0, tint);
            if ch { c[i] = v as u8; changed = true; }
            self.c.text_r(self.f.tiny, &format!("{}", c[i]), r.right(), r.y + i as i32 * self.px(24.0) + self.px(5.0), self.th.text_dim);
        }
        if changed { self.s.dpi_colors[idx] = c; self.dirty = true; }
    }

    fn page_lighting(&mut self, r: Rect) {
        let pad = self.px(24.0);
        let gap = self.px(16.0);
        let lw = (r.w as f32 * 0.42) as i32;
        let left = Rect::new(r.x + pad, r.y + pad, lw, r.h - pad * 2);
        let right = Rect::new(left.right() + gap, r.y + pad, r.right() - pad - left.right() - gap, r.h - pad * 2);
        self.c.fill_round(right, self.px(16.0), self.th.card);
        self.c.stroke_round(right, self.px(16.0), self.th.line, 1);
        self.draw_mouse(Rect::new(right.x + self.px(10.0), right.y + self.px(24.0), right.w - self.px(20.0), right.h - self.px(56.0)), false, None, true);
        // preview caption
        let fcol = rgb(self.s.led_color[0], self.s.led_color[1], self.s.led_color[2]);
        let f2 = rgb(self.s.led_secondary[0], self.s.led_secondary[1], self.s.led_secondary[2]);
        self.c.text(self.f.tiny, "实时预览", right.x + self.px(20.0), right.y + self.px(16.0), self.th.text_dim);
        let dots = right.right() - self.px(20.0);
        self.c.ellipse(dots - self.px(20.0), right.y + self.px(22.0), self.px(5.0), self.px(5.0), f2);
        self.c.ellipse(dots - self.px(8.0), right.y + self.px(22.0), self.px(5.0), self.px(5.0), fcol);

        // controls
        self.c.fill_round(left, self.px(16.0), self.th.card);
        self.c.stroke_round(left, self.px(16.0), self.th.line, 1);
        self.c.text(self.f.h3, "灯效模式", left.x + self.px(20.0), left.y + self.px(18.0), self.th.text);
        let effects = ["关闭", "常亮", "呼吸", "彩虹", "反应", "流光", "多彩", "双色"];
        let cols = 4;
        let cw = (left.w - self.px(40.0) - self.px(8.0) * 3) / cols;
        for (i, name) in effects.iter().enumerate() {
            let x = left.x + self.px(20.0) + (i as i32 % cols) * (cw + self.px(8.0));
            let y = left.y + self.px(50.0) + (i as i32 / cols) * self.px(40.0);
            if self.chip(800 + i as u32, Rect::new(x, y, cw, self.px(32.0)), name, self.s.led_effect as usize == i) {
                self.s.led_effect = i as u8;
                self.dirty = true;
            }
        }
        let mut y = left.y + self.px(50.0) + 2 * self.px(40.0) + self.px(22.0);
        self.label_row("速度", &format!("{}", self.s.led_speed), Rect::new(left.x + self.px(20.0), y, left.w - self.px(40.0), self.px(18.0)));
        let (nv, ch) = { let id = 811u32; self.slider(id, Rect::new(left.x + self.px(20.0), y + self.px(22.0), left.w - self.px(40.0), self.px(20.0)), self.s.led_speed as f32, 0.0, 15.0, 1.0) };
        if ch { self.s.led_speed = nv as u8; self.dirty = true; }
        y += self.px(74.0);
        self.color_block("主色", 0usize, left, y);
        y += self.px(84.0);
        self.color_block("副色", 1usize, left, y);
        y += self.px(78.0);
        self.c.fill_round(Rect::new(left.x + self.px(20.0), y, left.w - self.px(40.0), self.px(46.0)), self.px(10.0), blend(self.th.card, self.th.bg, 0.5));
        self.c.text(self.f.tiny, "同时作用于 LOGO、左右灯带与滚轮灯环", left.x + self.px(32.0), y + self.px(10.0), self.th.text_mute);
        self.c.text(self.f.tiny, "关闭灯效可延长无线续航", left.x + self.px(32.0), y + self.px(26.0), self.th.text_mute);
        y += self.px(64.0);
        self.c.text(self.f.small, "快速配色", left.x + self.px(20.0), y, self.th.text_dim);
        let presets: [[u8; 3]; 9] = [
            [0, 169, 224], [46, 204, 143], [114, 92, 255], [236, 72, 153],
            [255, 82, 82], [255, 150, 40], [255, 214, 64], [120, 200, 255], [235, 238, 245],
        ];
        let step = (left.w - self.px(40.0)) / presets.len() as i32;
        for (i, c) in presets.iter().enumerate() {
            let cx = left.x + self.px(20.0) + i as i32 * step + step / 2;
            let cy = y + self.px(30.0);
            let sel = self.s.led_color == *c;
            if sel {
                self.c.ellipse(cx, cy, self.px(13.0), self.px(13.0), self.th.accent);
            }
            self.c.ellipse(cx, cy, self.px(10.0), self.px(10.0), rgb(c[0], c[1], c[2]));
            let hitr = Rect::new(cx - self.px(12.0), cy - self.px(12.0), self.px(24.0), self.px(24.0));
            if self.hit(hitr) { self.hot = 850 + i as u32; }
            if self.hit(hitr) && self.clicked { self.s.led_color = *c; self.dirty = true; }
        }
    }

    fn color_block(&mut self, title: &str, which: usize, card: Rect, y: i32) {
        let col = if which == 0 { self.s.led_color } else { self.s.led_secondary };
        let hexs = format!("#{:02X}{:02X}{:02X}", col[0], col[1], col[2]);
        self.c.fill_round(Rect::new(card.x + self.px(20.0), y + self.px(6.0), self.px(14.0), self.px(14.0)), self.px(4.0), rgb(col[0], col[1], col[2]));
        self.c.text(self.f.small, title, card.x + self.px(42.0), y + self.px(2.0), self.th.text_dim);
        self.c.text_r(self.f.small, &hexs, card.right() - self.px(20.0), y + self.px(2.0), self.th.text);
        let mut c = col;
        let mut ch = false;
        for i in 0..3usize {
            let sl = Rect::new(card.x + self.px(20.0) + self.px(24.0) + i as i32 * ((card.w - self.px(64.0)) / 3), y + self.px(30.0), (card.w - self.px(64.0)) / 3 - self.px(10.0), self.px(16.0));
            let tint = [rgb(232, 84, 92), rgb(72, 199, 116), rgb(84, 140, 240)][i];
            let (v, d) = { let id = 820 + which as u32 * 3 + i as u32; self.slider_tint(id, sl, c[i] as f32, 0.0, 255.0, 1.0, tint) };
            if d { c[i] = v as u8; ch = true; }
            let lx = card.x + self.px(20.0) + i as i32 * ((card.w - self.px(64.0)) / 3);
            self.c.text(self.f.tiny, ["R", "G", "B"][i], lx, y + self.px(32.0), self.th.text_mute);
        }
        if ch { if which == 0 { self.s.led_color = c; } else { self.s.led_secondary = c; } self.dirty = true; }
    }

    fn label_row(&mut self, a: &str, b: &str, r: Rect) {
        self.c.text(self.f.small, a, r.x, r.y, self.th.text_dim);
        self.c.text_r(self.f.small, b, r.right(), r.y, self.th.text);
    }

    fn page_buttons(&mut self, r: Rect) {
        let pad = self.px(24.0);
        let gap = self.px(16.0);
        let lw = (r.w as f32 * 0.44) as i32;
        let left = Rect::new(r.x + pad, r.y + pad, lw, r.h - pad * 2);
        let right = Rect::new(left.right() + gap, r.y + pad, r.right() - pad - left.right() - gap, r.h - pad * 2);
        self.c.fill_round(left, self.px(16.0), self.th.card);
        self.c.stroke_round(left, self.px(16.0), self.th.line, 1);
        self.c.text(self.f.small, "点击图示按键进行设置", left.x + self.px(20.0), left.y + self.px(16.0), self.th.text_mute);
        self.draw_mouse(Rect::new(left.x, left.y + self.px(24.0), left.w, left.h - self.px(44.0)), true, Some(self.sel_key), true);

        self.c.fill_round(right, self.px(16.0), self.th.card);
        self.c.stroke_round(right, self.px(16.0), self.th.line, 1);
        let idx = self.sel_key.min(5);
        let keynames = ["左键", "右键", "中键", "侧键 后", "侧键 前", "DPI 键"];
        self.c.text(self.f.h2, &format!("{} · 按键 {}", idx + 1, keynames[idx]), right.x + self.px(22.0), right.y + self.px(18.0), self.th.text);
        self.c.text(self.f.small, &format!("当前功能：{}", fn_label(self.s.keys[idx], &self.s.macros)), right.x + self.px(22.0), right.y + self.px(48.0), self.th.accent);

        let list_top = right.y + self.px(78.0);
        let list = Rect::new(right.x + self.px(12.0), list_top, right.w - self.px(24.0), right.bottom() - list_top - self.px(12.0));
        let oldclip = self.c.clip_to(list);
        let mut y = list.y - self.scroll_buttons;
        let groups = [G_MOUSE, G_DPI, G_MEDIA, G_ADV, G_MACRO, G_DISABLE];
        let mut id = 900u32;
        for g in groups {
            if g == G_MACRO {
                self.c.text(self.f.tiny, "宏", list.x + self.px(8.0), y + self.px(4.0), self.th.text_mute);
                y += self.px(22.0);
                for m in self.s.macros.clone() {
                    let item = Rect::new(list.x + self.px(4.0), y, list.w - self.px(8.0), self.px(34.0));
                    if item.y >= list.y && item.bottom() <= list.bottom() {
                        let sel = self.s.keys[idx] == 0x05000000 | (m.id as u32) << 16;
                        if self.list_item(id, item, &format!("宏 · {}", m.name), sel) {
                            self.s.keys[idx] = 0x05000000 | (m.id as u32) << 16;
                            self.dirty = true;
                        }
                        id += 1;
                    }
                    y += self.px(36.0);
                }
                continue;
            }
            self.c.text(self.f.tiny, group_name(g), list.x + self.px(8.0), y + self.px(4.0), self.th.text_mute);
            y += self.px(22.0);
            for f in FN_TABLE.iter().filter(|f| f.group == g) {
                let item = Rect::new(list.x + self.px(4.0), y, list.w - self.px(8.0), self.px(34.0));
                if item.y >= list.y && item.bottom() <= list.bottom() {
                    let sel = self.s.keys[idx] == f.id;
                    if self.list_item(id, item, f.name, sel) {
                        self.s.keys[idx] = f.id;
                        self.dirty = true;
                    }
                    id += 1;
                }
                y += self.px(36.0);
            }
        }
        let total = y - list.y + self.scroll_buttons;
        let max = (total - list.h).max(0);
        if self.hit(list) && self.wheel != 0 {
            self.scroll_buttons = (self.scroll_buttons - self.wheel * self.px(24.0)).clamp(0, max);
        }
        self.c.restore_clip(oldclip);
        if max > 0 {
            let frac = list.h as f32 / total as f32;
            let bh = (list.h as f32 * frac) as i32;
            let by = list.y + ((list.h - bh) as f32 * (self.scroll_buttons as f32 / max as f32)) as i32;
            self.c.fill_round(Rect::new(list.right() - self.px(4.0), by, self.px(4.0), bh), 2, self.th.line_hi);
        }
    }

    fn list_item(&mut self, id: u32, r: Rect, label: &str, selected: bool) -> bool {
        let hov = self.hit(r);
        if hov { self.hot = id; }
        if selected {
            self.c.fill_round(r, self.px(8.0), self.th.accent_dim);
        } else if hov {
            self.c.fill_round(r, self.px(8.0), self.th.card_hi);
        }
        self.c.text(self.f.body, label, r.x + self.px(12.0), r.y + self.px(8.0), if selected { self.th.text } else { self.th.text_dim });
        if selected {
            self.c.fill_round(Rect::new(r.x, r.y + self.px(9.0), self.px(3.0), r.h - self.px(18.0)), 2, self.th.accent);
        }
        hov && self.clicked
    }

    fn page_macros(&mut self, r: Rect) {
        let pad = self.px(24.0);
        let gap = self.px(16.0);
        let lw = self.px(260.0);
        let left = Rect::new(r.x + pad, r.y + pad, lw, r.h - pad * 2);
        let right = Rect::new(left.right() + gap, r.y + pad, r.right() - pad - left.right() - gap, r.h - pad * 2);
        self.c.fill_round(left, self.px(16.0), self.th.card);
        self.c.stroke_round(left, self.px(16.0), self.th.line, 1);
        self.c.text(self.f.h3, "宏列表", left.x + self.px(18.0), left.y + self.px(16.0), self.th.text);
        let mut y = left.y + self.px(50.0);
        for (i, m) in self.s.macros.clone().iter().enumerate() {
            let item = Rect::new(left.x + self.px(10.0), y, left.w - self.px(20.0), self.px(54.0));
            let sel = self.sel_macro == i;
            let hov = self.hit(item);
            if hov { self.hot = 1000 + i as u32; }
            if sel { self.c.fill_round(item, self.px(10.0), self.th.accent_dim); }
            else if hov { self.c.fill_round(item, self.px(10.0), self.th.card_hi); }
            self.c.text(self.f.body, &m.name, item.x + self.px(14.0), item.y + self.px(10.0), if sel { self.th.text } else { self.th.text_dim });
            self.c.text(self.f.tiny, &format!("{} 个动作 · 槽位 {}", m.actions.len(), m.slot + 1), item.x + self.px(14.0), item.y + self.px(32.0), self.th.text_mute);
            if hov && self.clicked { self.sel_macro = i; }
            y += self.px(58.0);
        }

        self.c.fill_round(right, self.px(16.0), self.th.card);
        self.c.stroke_round(right, self.px(16.0), self.th.line, 1);
        if self.sel_macro >= self.s.macros.len() { self.sel_macro = 0; }
        let m = self.s.macros[self.sel_macro].clone();
        self.c.text(self.f.h2, &m.name, right.x + self.px(22.0), right.y + self.px(18.0), self.th.text);
        self.c.text(self.f.small, &format!("{} 个动作", m.actions.len()), right.x + self.px(22.0), right.y + self.px(46.0), self.th.text_mute);

        let btns = [
            ("录入按键", 1100u32),
            ("插入延时", 1101),
            ("清空", 1102),
            ("下发到鼠标", 1103),
        ];
        let mut bx = right.right() - self.px(22.0);
        for (label, id) in btns.iter().rev() {
            let w = self.c.text_w(self.f.small, label) + self.px(20.0);
            bx -= w;
            let primary = *id == 1103;
            if self.button_style(*id, Rect::new(bx, right.y + self.px(22.0), w, self.px(30.0)), label, primary, self.link.is_connected() || !primary) {
                match *id {
                    1100 => { self.capturing = true; self.toast("请按下要录制的按键，ESC 结束"); }
                    1101 => {
                        if let Some(mm) = self.s.macros.get_mut(self.sel_macro) {
                            mm.actions.push(Action { kind: ActKind::Delay, code: 0, delay: 50, vk_name: "延时 50ms".into() });
                        }
                    }
                    1102 => { if let Some(mm) = self.s.macros.get_mut(self.sel_macro) { mm.actions.clear(); } }
                    1103 => {
                        if let Some(mm) = self.s.macros.get(self.sel_macro).cloned() {
                            let ok = self.link.write_macro(&mm);
                            self.toast(if ok { "宏已下发" } else { "宏下发失败" });
                        }
                    }
                    _ => {}
                }
                save(&self.s);
            }
            bx -= self.px(8.0);
        }

        let list = Rect::new(right.x + self.px(16.0), right.y + self.px(70.0), right.w - self.px(32.0), right.bottom() - right.y - self.px(86.0));
        self.c.fill_round(list, self.px(10.0), blend(self.th.card, self.th.bg, 0.5));
        let oldclip = self.c.clip_to(list);
        let mut y = list.y + self.px(8.0) - self.scroll_macros;
        if m.actions.is_empty() {
            let bw = self.px(300.0);
            let bh = self.px(150.0);
            let bx = list.cx() - bw / 2;
            let by = list.cy() - bh / 2 - self.px(10.0);
            // keyboard glyph
            let kx = list.cx() - self.px(26.0);
            self.c.stroke_round(Rect::new(kx, by, self.px(52.0), self.px(34.0)), self.px(8.0), self.th.line_hi, 2);
            for r in 0..2 {
                for c in 0..5 {
                    self.c.fill_round(Rect::new(kx + self.px(8.0) + c * self.px(8.0), by + self.px(8.0) + r * self.px(9.0), self.px(4.0), self.px(4.0)), 1, self.th.line_hi);
                }
            }
            self.c.text_c(self.f.h3, "还没有动作", list.cx(), by + self.px(52.0), self.th.text);
            self.c.text_c(self.f.small, "点击右上角「录入按键」，然后按下想录进宏的键", list.cx(), by + self.px(76.0), self.th.text_mute);
            self.c.text_c(self.f.tiny, "Esc 结束录制 · 点击任意动作行可删除 · 支持插入延时", list.cx(), by + self.px(98.0), blend(self.th.text_mute, self.th.bg, 0.25));
            let _ = bx;
        }
        for (i, a) in m.actions.iter().enumerate() {
            let row = Rect::new(list.x + self.px(8.0), y, list.w - self.px(16.0), self.px(34.0));
            if row.y >= list.y && row.bottom() <= list.bottom() {
                let hov = self.hit(row);
                if hov { self.hot = 1200 + i as u32; }
                if hov { self.c.fill_round(row, self.px(7.0), self.th.card_hi); }
                let kind = match a.kind { ActKind::KeyDown => "按下", ActKind::KeyUp => "抬起", ActKind::MouseDown => "鼠标按下", ActKind::MouseUp => "鼠标抬起", ActKind::Delay => "延时" };
                let col = match a.kind { ActKind::Delay => self.th.warn, ActKind::KeyUp | ActKind::MouseUp => self.th.text_dim, _ => self.th.accent };
                self.c.fill_round(Rect::new(row.x + self.px(8.0), row.cy() - self.px(3.0), self.px(6.0), self.px(6.0)), 3, col);
                self.c.text(self.f.small, kind, row.x + self.px(24.0), row.cy() - self.px(8.0), self.th.text_dim);
                self.c.text(self.f.small, &a.vk_name, row.x + self.px(96.0), row.cy() - self.px(8.0), self.th.text);
                if a.kind == ActKind::Delay { self.c.text_r(self.f.tiny, &format!("{} ms", a.delay), row.right() - self.px(24.0), row.cy() - self.px(7.0), self.th.text_mute); }
                if hov && self.clicked {
                    if let Some(mm) = self.s.macros.get_mut(self.sel_macro) { mm.actions.remove(i); }
                    break;
                }
            }
            y += self.px(36.0);
        }
        let total = y - (list.y + self.px(8.0)) + self.scroll_macros;
        let max = (total - list.h).max(0);
        if self.hit(list) && self.wheel != 0 { self.scroll_macros = (self.scroll_macros - self.wheel * self.px(24.0)).clamp(0, max); }
        self.c.restore_clip(oldclip);
    }

    fn page_advanced(&mut self, r: Rect) {
        let pad = self.px(24.0);
        let gap = self.px(16.0);
        let cw = (r.w - pad * 2 - gap) / 2;
        let cards: [(i32, i32); 4] = [(0, 0), (1, 0), (0, 1), (1, 1)];
        let ch = (r.h - pad * 2 - gap) / 2;
        for (i, (cx, cyy)) in cards.iter().enumerate() {
            let card = Rect::new(r.x + pad + cx * (cw + gap), r.y + pad + cyy * (ch + gap), cw, ch);
            self.c.fill_round(card, self.px(16.0), self.th.card);
            self.c.stroke_round(card, self.px(16.0), self.th.line, 1);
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
        self.c.text(self.f.tiny, "USB 轮询频率，越高越跟手，也越耗电", card.x + self.px(22.0), card.y + self.px(44.0), self.th.text_mute);
        let opts: [u16; 4] = [125, 250, 500, 1000];
        let bw = (card.w - self.px(44.0) - self.px(12.0)) / 2;
        for (i, o) in opts.iter().enumerate() {
            let x = card.x + self.px(22.0) + (i as i32 % 2) * (bw + self.px(12.0));
            let y = card.y + self.px(76.0) + (i as i32 / 2) * self.px(52.0);
            if self.chip(1300 + i as u32, Rect::new(x, y, bw, self.px(40.0)), &format!("{} Hz", o), self.s.rate == *o) {
                self.s.rate = *o;
                self.dirty = true;
                if self.link.is_connected() { self.link.set_rate(*o); self.toast(&format!("回报率设为 {} Hz", o)); }
            }
        }
        let n = card.bottom() - self.px(64.0);
        self.c.fill_round(Rect::new(card.x + self.px(22.0), n, card.w - self.px(44.0), self.px(44.0)), self.px(10.0), blend(self.th.card, self.th.bg, 0.55));
        let ms = 1000.0 / self.s.rate.max(125) as f32;
        self.c.text(self.f.tiny, &format!("当前回报间隔 {:.2} ms · 无线模式下高回报率更耗电", ms), card.x + self.px(34.0), n + self.px(14.0), self.th.text_mute);
    }

    fn card_sensor(&mut self, card: Rect) {
        self.c.text(self.f.h3, "传感器", card.x + self.px(22.0), card.y + self.px(18.0), self.th.text);
        self.c.text(self.f.tiny, "按键去抖与静默高度（LOD）", card.x + self.px(22.0), card.y + self.px(44.0), self.th.text_mute);
        let mut y = card.y + self.px(82.0);
        self.label_row("去抖时间", &format!("{} ms", self.s.debounce), Rect::new(card.x + self.px(22.0), y, card.w - self.px(44.0), self.px(18.0)));
        let (v, ch) = { let id = 1350u32; self.slider(id, Rect::new(card.x + self.px(22.0), y + self.px(24.0), card.w - self.px(44.0), self.px(18.0)), self.s.debounce as f32, 4.0, 20.0, 2.0) };
        if ch { self.s.debounce = v as u8; self.dirty = true; }
        y += self.px(76.0);
        self.c.text(self.f.small, "静默高度 (LOD)", card.x + self.px(22.0), y, self.th.text_dim);
        self.c.text(self.f.tiny, "抬起鼠标后停止追踪的高度", card.x + self.px(22.0), y + self.px(20.0), self.th.text_mute);
        for i in 0..2 {
            let b = Rect::new(card.x + self.px(22.0) + i * self.px(82.0), y + self.px(44.0), self.px(74.0), self.px(34.0));
            if self.chip(1360 + i as u32, b, &format!("{} mm", i + 1), self.s.lod as i32 == i + 1) {
                self.s.lod = i as u8 + 1;
                self.dirty = true;
            }
        }
    }

    fn card_behavior(&mut self, card: Rect) {
        self.c.text(self.f.h3, "算法与省电", card.x + self.px(22.0), card.y + self.px(18.0), self.th.text);
        let rows = [
            ("涟漪控制", "抑制高速移动抖动", 0u32),
            ("直线修正", "自动修正水平垂直", 1),
            ("运动同步", "传感器与回报率同步", 2),
            ("省电模式", "降低功耗的轮询策略", 3),
        ];
        let mut y = card.y + self.px(52.0);
        let vals = [self.s.ripple, self.s.angle_snap, self.s.motion_sync, self.s.efficiency];
        for (i, (name, desc, id)) in rows.iter().enumerate() {
            self.c.text(self.f.body, name, card.x + self.px(22.0), y, self.th.text);
            self.c.text(self.f.tiny, desc, card.x + self.px(22.0), y + self.px(20.0), self.th.text_mute);
            let t = Rect::new(card.right() - self.px(74.0), y + self.px(4.0), self.px(44.0), self.px(22.0));
            if self.toggle(1400 + *id, t, vals[i]) {
                match i {
                    0 => self.s.ripple = !self.s.ripple,
                    1 => self.s.angle_snap = !self.s.angle_snap,
                    2 => self.s.motion_sync = !self.s.motion_sync,
                    _ => self.s.efficiency = !self.s.efficiency,
                }
                self.dirty = true;
            }
            y += self.px(50.0);
        }
    }

    fn card_about(&mut self, card: Rect) {
        self.c.text(self.f.h3, "设备与固件", card.x + self.px(22.0), card.y + self.px(18.0), self.th.text);
        let mut y = card.y + self.px(54.0);
        let info = self.link.info.clone();
        let rows = [
            ("设备", "AZZOR AZ50 无线鼠标".to_string()),
            ("VID / PID", format!("088D / {:04X}", if self.link.wired { PID_WIRED } else { PID_WIRELESS })),
            ("固件", info.as_ref().map(|i| format!("v{}.{}", i.fw >> 8, i.fw & 0xFF)).unwrap_or("—".into())),
            ("标识", info.as_ref().map(|i| String::from_utf8_lossy(&i.identify).trim_end_matches('\0').to_string()).unwrap_or("—".into())),
            ("通道", match self.link.dev.as_ref().map(|d| d.transport) {
                Some(crate::device::Transport::Feature) => "Feature Report".to_string(),
                Some(crate::device::Transport::Interrupt) => "Interrupt Pipe".to_string(),
                None => "—".to_string(),
            }),
        ];
        for (k, v) in rows.iter() {
            self.c.text(self.f.small, k, card.x + self.px(22.0), y, self.th.text_mute);
            self.c.text_r(self.f.small, v, card.right() - self.px(22.0), y, self.th.text);
            y += self.px(28.0);
        }
        let b = Rect::new(card.x + self.px(22.0), card.bottom() - self.px(52.0), card.w - self.px(44.0), self.px(34.0));
        if self.button_style(1500, b, "查看通信日志", false, true) { self.log_open = !self.log_open; }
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

    fn draw_reset_dialog(&mut self) {
        self.c.fill(Rect::new(0, 0, self.c.w, self.c.h), rgb(4, 6, 9));
        let w = self.px(420.0);
        let h = self.px(196.0);
        let r = Rect::new((self.c.w - w) / 2, (self.c.h - h) / 2, w, h);
        self.c.fill_round(r, self.px(16.0), self.th.card);
        self.c.stroke_round(r, self.px(16.0), self.th.line_hi, 1);
        self.c.text(self.f.h2, "恢复默认设置？", r.x + self.px(26.0), r.y + self.px(26.0), self.th.text);
        self.c.text(self.f.small, "本机配置将恢复为出厂值，并可同步写入鼠标。", r.x + self.px(26.0), r.y + self.px(58.0), self.th.text_mute);
        let bw = (r.w - self.px(52.0) - self.px(12.0)) / 2;
        let b1 = Rect::new(r.x + self.px(26.0), r.bottom() - self.px(62.0), bw, self.px(38.0));
        let b2 = Rect::new(b1.right() + self.px(12.0), b1.y, bw, self.px(38.0));
        if self.button_style(1600, b1, "取消", false, true) { self.confirm_reset = false; }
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

pub fn effect_name(e: u8) -> &'static str {
    match e { 0 => "关闭", 1 => "常亮", 2 => "呼吸", 3 => "彩虹", 4 => "反应", 5 => "流光", 6 => "多彩", _ => "双色" }
}

fn mouse_outline(cx: i32, cy: i32, w: i32, h: i32) -> Vec<POINT> {
    let mut pts = Vec::new();
    let n = 90;
    let a = w as f32 / 2.0;
    let b = h as f32 / 2.0;
    for i in 0..n {
        let t = i as f32 / n as f32 * core::f32::consts::TAU;
        let mut x = a * t.cos();
        let mut y = b * t.sin();
        // taper the back (bottom) of the shell
        let ny = y / b;
        if ny > 0.0 {
            let k = 1.0 - 0.22 * ny.powf(1.4);
            x *= k;
        } else {
            let k = 1.0 - 0.10 * (-ny).powf(2.0);
            x *= k;
        }
        pts.push(POINT { x: cx + x as i32, y: cy + y as i32 });
    }
    pts
}
