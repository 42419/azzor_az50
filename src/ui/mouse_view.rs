//! Mouse renderer shared by the device, lighting and buttons pages.

use super::*;

/// Button hotspot centres in normalised image coordinates:
/// left, right, middle (wheel), back side, forward side, DPI button.
const HOTSPOTS: [(f32, f32); 6] = [
    (0.235, 0.118),
    (0.700, 0.112),
    (0.505, 0.196),
    (0.105, 0.452),
    (0.105, 0.575),
    (0.512, 0.372),
];

impl App {
    /// Draws the embedded mouse bitmap fitted into `r`. When `interactive` is
    /// set, numbered button badges are drawn and clicking one selects it.
    pub(crate) fn draw_mouse(&mut self, r: Rect, interactive: bool, sel: Option<usize>, glow: bool) {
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
        self.c.glow(
            x + ww / 2,
            y + hh + self.px(2.0),
            (ww as f32 * 0.30) as i32,
            rgb(0, 0, 0),
            self.th.card,
            0.35,
        );
        if glow {
            let pulse = 0.80 + 0.20 * (self.anim * 0.55).sin();
            if lit {
                self.c.glow(
                    x + ww / 2,
                    y + (hh as f32 * 0.62) as i32,
                    (ww as f32 * 0.62) as i32,
                    lc,
                    self.th.card,
                    0.55 * pulse,
                );
                self.c.glow(
                    x + ww / 2,
                    y + (hh as f32 * 0.55) as i32,
                    (ww as f32 * 0.30) as i32,
                    lc2,
                    self.th.card,
                    0.30 * pulse,
                );
            }
        }
        if let Some(b) = self.mouse_img.as_mut() {
            self.c.blit(Rect::new(x, y, ww, hh), b);
        }
        if interactive {
            for (i, p) in HOTSPOTS.iter().enumerate() {
                let cx = x + (ww as f32 * p.0) as i32;
                let cy = y + (hh as f32 * p.1) as i32;
                let rr = self.px(13.0);
                let act = sel == Some(i);
                let hid = Rect::new(cx - rr, cy - rr, rr * 2, rr * 2);
                let hov = self.hit(hid);
                if hov {
                    self.hot = 200 + i as u32;
                }
                let (ring, fill, fg) = if act {
                    (self.th.accent, self.th.accent, rgb(255, 255, 255))
                } else if hov {
                    (rgb(255, 255, 255), self.th.accent, rgb(255, 255, 255))
                } else {
                    (
                        blend(self.th.bg, rgb(255, 255, 255), 0.18),
                        blend(self.th.bg, rgb(0, 0, 0), 0.05),
                        self.th.text_dim,
                    )
                };
                self.c.ellipse(cx, cy, rr + self.px(2.0), rr + self.px(2.0), ring);
                self.c.ellipse(cx, cy, rr, rr, fill);
                self.c.text_c(self.f.small, &format!("{}", i + 1), cx, cy - self.px(8.0), fg);
                if hov && self.clicked {
                    self.sel_key = i;
                }
            }
        }
        self.c.restore_clip(old_clip);
    }
}