//! Reusable widgets: buttons, chips, sliders, toggles, scroll helpers.
//!
//! Every widget takes its own hit rect and returns a plain `bool`
//! ("clicked" / "changed"), so pages stay declarative.

use super::*;

impl App {
    pub(crate) fn hit(&self, r: Rect) -> bool {
        r.contains(self.mouse)
    }

    /// Panel card: rounded fill plus 1px outline.
    pub(crate) fn panel(&mut self, r: Rect, radius: f32) {
        self.c.fill_round(r, self.px(radius), self.th.card);
        self.c.stroke_round(r, self.px(radius), self.th.line, 1);
    }

    /// Filled rounded button; `primary` buttons use the accent colour.
    pub(crate) fn button_style(&mut self, id: u32, r: Rect, label: &str, primary: bool, enabled: bool) -> bool {
        let hovered = enabled && self.hit(r);
        if hovered {
            self.hot = id;
        }
        let pressed = self.active == id && hovered;
        let bg = if !enabled {
            self.th.card
        } else if primary {
            if pressed {
                blend(self.th.accent, rgb(0, 0, 0), 0.25)
            } else if hovered {
                blend(self.th.accent, rgb(255, 255, 255), 0.12)
            } else {
                self.th.accent
            }
        } else if pressed {
            self.th.card_hi
        } else if hovered {
            blend(self.th.card_hi, self.th.line_hi, 0.5)
        } else {
            self.th.card
        };
        let fg = if !enabled {
            self.th.text_mute
        } else if primary {
            self.th.accent_text
        } else {
            self.th.text
        };
        self.c.fill_round(r, self.px(9.0), bg);
        if !primary && enabled {
            self.c.stroke_round(r, self.px(9.0), if hovered { self.th.line_hi } else { self.th.line }, 1);
        }
        let fh = self.c.text_h(self.f.h3);
        self.c.text_c(self.f.h3, label, r.cx(), r.y + (r.h - fh * 4 / 5) / 2 - 1, fg);
        hovered && self.clicked
    }

    /// Selectable pill used for option groups.
    pub(crate) fn chip(&mut self, id: u32, r: Rect, label: &str, selected: bool) -> bool {
        let hovered = self.hit(r);
        if hovered {
            self.hot = id;
        }
        let bg = if selected {
            self.th.accent_dim
        } else if hovered {
            self.th.card_hi
        } else {
            self.th.card
        };
        let fg = if selected || hovered { self.th.text } else { self.th.text_dim };
        self.c.fill_round(r, self.px(8.0), bg);
        let border = if selected { self.th.accent } else { self.th.line };
        self.c.stroke_round(r, self.px(8.0), border, 1);
        let fh = self.c.text_h(self.f.small);
        self.c.text_c(self.f.small, label, r.cx(), r.y + (r.h - fh * 4 / 5) / 2 - 1, fg);
        hovered && self.clicked
    }

    /// Accent-tinted slider.
    pub(crate) fn slider(&mut self, id: u32, r: Rect, v: f32, lo: f32, hi: f32, step: f32) -> (f32, bool) {
        self.slider_tint(id, r, v, lo, hi, step, self.th.accent)
    }

    /// Slider with a custom fill colour; returns `(value, changed)`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn slider_tint(&mut self, id: u32, r: Rect, v: f32, lo: f32, hi: f32, step: f32, tint: u32) -> (f32, bool) {
        let hovered = self.hit(r);
        if hovered {
            self.hot = id;
        }
        let quantize = |px: i32| -> f32 {
            let t = ((px - r.x) as f32 / r.w.max(1) as f32).clamp(0.0, 1.0);
            ((lo + (hi - lo) * t) / step).round() * step
        };
        let mut changed = false;
        let mut val = v;
        if self.active == id {
            if self.down {
                let nv = quantize(self.mouse.0);
                if (nv - v).abs() > 0.0001 {
                    val = nv;
                    changed = true;
                }
            } else {
                self.active = 0;
                self.drag = 0;
            }
        }
        if hovered && self.clicked {
            self.active = id;
            self.drag = id;
            let nv = quantize(self.mouse.0);
            if (nv - v).abs() > 0.0001 {
                val = nv;
                changed = true;
            }
        }
        let track = Rect { x: r.x, y: r.cy() - self.px(2.0), w: r.w, h: self.px(4.0) };
        self.c.fill_round(track, self.px(2.0), self.th.line);
        let t = ((val - lo) / (hi - lo)).clamp(0.0, 1.0);
        let fillw = (r.w as f32 * t) as i32;
        if fillw > 2 {
            self.c.fill_round(Rect { x: r.x, y: track.y, w: fillw, h: track.h }, self.px(2.0), tint);
        }
        let kx = r.x + fillw;
        let active = hovered || self.active == id;
        let kr = if active { self.px(7.5) } else { self.px(6.0) };
        self.c.ellipse(kx, r.cy(), kr + 2, kr + 2, self.th.card);
        let knob = if active { rgb(255, 255, 255) } else { self.th.text };
        self.c.ellipse(kx, r.cy(), kr, kr, knob);
        (val, changed)
    }

    /// On/off switch.
    pub(crate) fn toggle(&mut self, id: u32, r: Rect, on: bool) -> bool {
        let hovered = self.hit(r);
        if hovered {
            self.hot = id;
        }
        let h = r.h;
        let knob = h - self.px(4.0);
        let bg = if on { self.th.accent } else { self.th.line_hi };
        self.c.fill_round(r, h / 2, bg);
        let kx = if on { r.x + r.w - knob - self.px(2.0) } else { r.x + self.px(2.0) };
        self.c.ellipse(kx + knob / 2, r.y + h / 2, knob / 2, knob / 2, rgb(255, 255, 255));
        hovered && self.clicked
    }

    /// Left label / right value pair.
    pub(crate) fn label_row(&mut self, a: &str, b: &str, r: Rect) {
        self.c.text(self.f.small, a, r.x, r.y, self.th.text_dim);
        self.c.text_r(self.f.small, b, r.right(), r.y, self.th.text);
    }

    /// Draws the label and tinted slider of one RGB channel (R=0, G=1, B=2).
    /// The caller places any numeric readout itself. Returns `true` on change.
    pub(crate) fn channel_slider(
        &mut self,
        id: u32,
        slider: Rect,
        label: &str,
        label_pos: (i32, i32),
        channel: usize,
        value: &mut u8,
    ) -> bool {
        self.c.text(self.f.tiny, label, label_pos.0, label_pos.1, self.th.text_mute);
        let (v, changed) = self.slider_tint(
            id,
            slider,
            *value as f32,
            0.0,
            255.0,
            1.0,
            CHANNEL_TINTS[channel],
        );
        if changed {
            *value = v as u8;
        }
        changed
    }

    /// Applies the wheel to a scroll offset inside `area` and clamps it.
    /// `content_h` is the total content height; returns `(offset, max_scroll)`.
    pub(crate) fn wheel_scroll(&mut self, area: Rect, offset: i32, content_h: i32) -> (i32, i32) {
        let max = (content_h - area.h).max(0);
        let mut v = offset.clamp(0, max);
        if self.hit(area) && self.wheel != 0 {
            v = (v - self.wheel * self.px(24.0)).clamp(0, max);
        }
        (v, max)
    }

    /// Slim scrollbar on the right edge of `area` (only drawn when needed).
    pub(crate) fn scrollbar(&mut self, area: Rect, offset: i32, content_h: i32, max: i32) {
        if max <= 0 || content_h <= 0 {
            return;
        }
        let frac = area.h as f32 / content_h as f32;
        let bh = (area.h as f32 * frac) as i32;
        let by = area.y + ((area.h - bh) as f32 * (offset as f32 / max as f32)) as i32;
        self.c.fill_round(
            Rect::new(area.right() - self.px(4.0), by, self.px(4.0), bh),
            2,
            self.th.line_hi,
        );
    }
}