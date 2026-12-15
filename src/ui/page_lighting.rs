//! Lighting page: effect mode, speed, primary/secondary colours, presets.

use super::*;

/// Quick-pick colour presets shown under the colour sliders.
const PRESETS: [[u8; 3]; 9] = [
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

impl App {
    pub(crate) fn page_lighting(&mut self, r: Rect) {
        let lw = (r.w as f32 * 0.42) as i32;
        let (left, right) = self.columns(r, lw);

        self.panel(right, CARD_RADIUS);
        self.draw_mouse(
            Rect::new(right.x + self.px(10.0), right.y + self.px(24.0), right.w - self.px(20.0), right.h - self.px(56.0)),
            false,
            None,
            true,
        );
        // preview caption with primary / secondary colour dots
        let fcol = rgb(self.s.led_color[0], self.s.led_color[1], self.s.led_color[2]);
        let f2 = rgb(self.s.led_secondary[0], self.s.led_secondary[1], self.s.led_secondary[2]);
        self.c.text(self.f.tiny, "实时预览", right.x + self.px(20.0), right.y + self.px(16.0), self.th.text_dim);
        let dots = right.right() - self.px(20.0);
        self.c.ellipse(dots - self.px(20.0), right.y + self.px(22.0), self.px(5.0), self.px(5.0), f2);
        self.c.ellipse(dots - self.px(8.0), right.y + self.px(22.0), self.px(5.0), self.px(5.0), fcol);

        // controls
        self.panel(left, CARD_RADIUS);
        self.c.text(self.f.h3, "灯效模式", left.x + self.px(20.0), left.y + self.px(18.0), self.th.text);
        let effects = ["关闭", "常亮", "呼吸", "彩虹", "反应", "流光", "多彩", "双色"];
        let cols = 4;
        let cw = (left.w - self.px(40.0) - self.px(8.0) * 3) / cols;
        for (i, name) in effects.iter().enumerate() {
            let x = left.x + self.px(20.0) + (i as i32 % cols) * (cw + self.px(8.0));
            let y = left.y + self.px(50.0) + (i as i32 / cols) * self.px(40.0);
            if self.chip(800 + i as u32, Rect::new(x, y, cw, self.px(32.0)), name, self.s.led_effect as usize == i) {
                self.s.led_effect = i as u8;
            }
        }
        let mut y = left.y + self.px(50.0) + 2 * self.px(40.0) + self.px(22.0);
        self.label_row(
            "速度",
            &format!("{}", self.s.led_speed),
            Rect::new(left.x + self.px(20.0), y, left.w - self.px(40.0), self.px(18.0)),
        );
        let (nv, ch) = self.slider(
            811,
            Rect::new(left.x + self.px(20.0), y + self.px(22.0), left.w - self.px(40.0), self.px(20.0)),
            self.s.led_speed as f32,
            0.0,
            15.0,
            1.0,
        );
        if ch {
            self.s.led_speed = nv as u8;
        }
        y += self.px(74.0);
        self.color_block("主色", 0usize, left, y);
        y += self.px(84.0);
        self.color_block("副色", 1usize, left, y);
        y += self.px(78.0);
        self.c.fill_round(
            Rect::new(left.x + self.px(20.0), y, left.w - self.px(40.0), self.px(46.0)),
            self.px(10.0),
            blend(self.th.card, self.th.bg, 0.5),
        );
        self.c.text(
            self.f.tiny,
            "同时作用于 LOGO、左右灯带与滚轮灯环",
            left.x + self.px(32.0),
            y + self.px(10.0),
            self.th.text_mute,
        );
        self.c.text(self.f.tiny, "关闭灯效可延长无线续航", left.x + self.px(32.0), y + self.px(26.0), self.th.text_mute);
        y += self.px(64.0);
        self.c.text(self.f.small, "快速配色", left.x + self.px(20.0), y, self.th.text_dim);
        let step = (left.w - self.px(40.0)) / PRESETS.len() as i32;
        for (i, c) in PRESETS.iter().enumerate() {
            let cx = left.x + self.px(20.0) + i as i32 * step + step / 2;
            let cy = y + self.px(30.0);
            let sel = self.s.led_color == *c;
            if sel {
                self.c.ellipse(cx, cy, self.px(13.0), self.px(13.0), self.th.accent);
            }
            self.c.ellipse(cx, cy, self.px(10.0), self.px(10.0), rgb(c[0], c[1], c[2]));
            let hitr = Rect::new(cx - self.px(12.0), cy - self.px(12.0), self.px(24.0), self.px(24.0));
            if self.hit(hitr) {
                self.hot = 850 + i as u32;
            }
            if self.hit(hitr) && self.clicked {
                self.s.led_color = *c;
            }
        }
    }

    /// One colour group: swatch + hex caption and three channel sliders.
    /// `which` selects primary (0) or secondary (1) colour.
    fn color_block(&mut self, title: &str, which: usize, card: Rect, y: i32) {
        let mut c = if which == 0 { self.s.led_color } else { self.s.led_secondary };
        self.c.fill_round(
            Rect::new(card.x + self.px(20.0), y + self.px(6.0), self.px(14.0), self.px(14.0)),
            self.px(4.0),
            rgb(c[0], c[1], c[2]),
        );
        self.c.text(self.f.small, title, card.x + self.px(42.0), y + self.px(2.0), self.th.text_dim);
        self.c.text_r(self.f.small, &hex(c), card.right() - self.px(20.0), y + self.px(2.0), self.th.text);
        let mut changed = false;
        let colw = (card.w - self.px(64.0)) / 3;
        for i in 0..3usize {
            let lx = card.x + self.px(20.0) + i as i32 * colw;
            let sl = Rect::new(lx + self.px(24.0), y + self.px(30.0), colw - self.px(10.0), self.px(16.0));
            let id = 820 + which as u32 * 3 + i as u32;
            if self.channel_slider(id, sl, CHANNEL_LABELS[i], (lx, y + self.px(32.0)), i, &mut c[i]) {
                changed = true;
            }
        }
        if changed {
            if which == 0 {
                self.s.led_color = c;
            } else {
                self.s.led_secondary = c;
            }
        }
    }
}