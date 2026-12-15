//! GDI drawing primitives on top of a memory DC.
//!
//! Every widget paints through a [`Canvas`]; the canvas tracks the clip
//! rectangle in software so nested scroll areas can clip cheaply without
//! creating GDI regions.

use crate::sys::*;
use crate::util::blend;

#[derive(Clone, Copy)]
pub struct Canvas {
    pub hdc: HDC,
    pub w: i32,
    pub h: i32,
    pub clip: (i32, i32, i32, i32),
}

impl Canvas {
    pub fn new(hdc: HDC, w: i32, h: i32) -> Canvas {
        unsafe { SetBkMode(hdc, TRANSPARENT) };
        Canvas { hdc, w, h, clip: (0, 0, w, h) }
    }

    pub fn clip_to(&mut self, r: Rect) -> (i32, i32, i32, i32) {
        let old = self.clip;
        self.clip = (
            r.x.max(old.0),
            r.y.max(old.1),
            (r.x + r.w).min(old.2),
            (r.y + r.h).min(old.3),
        );
        old
    }

    pub fn restore_clip(&mut self, c: (i32, i32, i32, i32)) {
        self.clip = c;
    }

    fn brush(&self, c: u32) -> HBRUSH {
        unsafe { CreateSolidBrush(c) }
    }

    fn pen(&self, c: u32, w: i32) -> HPEN {
        unsafe { CreatePen(PS_SOLID, w, c) }
    }

    pub fn intersect(&self, r: Rect) -> Rect {
        let x0 = r.x.max(self.clip.0);
        let y0 = r.y.max(self.clip.1);
        let x1 = (r.x + r.w).min(self.clip.2);
        let y1 = (r.y + r.h).min(self.clip.3);
        Rect { x: x0, y: y0, w: (x1 - x0).max(0), h: (y1 - y0).max(0) }
    }

    pub fn fill(&mut self, r: Rect, c: u32) {
        let rr = self.intersect(r);
        if rr.w <= 0 || rr.h <= 0 {
            return;
        }
        unsafe {
            let b = self.brush(c);
            let rc = RECT { left: rr.x, top: rr.y, right: rr.x + rr.w, bottom: rr.y + rr.h };
            FillRect(self.hdc, &rc, b);
            DeleteObject(b);
        }
    }

    pub fn fill_round(&mut self, r: Rect, radius: i32, c: u32) {
        let rr = self.intersect(r);
        if rr.w <= 0 || rr.h <= 0 {
            return;
        }
        unsafe {
            let b = self.brush(c);
            let p = self.pen(c, 1);
            let ob = SelectObject(self.hdc, b);
            let op = SelectObject(self.hdc, p);
            let d = radius * 2;
            RoundRect(self.hdc, r.x, r.y, r.x + r.w, r.y + r.h, d, d);
            SelectObject(self.hdc, ob);
            SelectObject(self.hdc, op);
            DeleteObject(b);
            DeleteObject(p);
        }
    }

    pub fn stroke_round(&mut self, r: Rect, radius: i32, c: u32, w: i32) {
        unsafe {
            let b = GetStockObject(5); // NULL_BRUSH
            let p = self.pen(c, w);
            let ob = SelectObject(self.hdc, b);
            let op = SelectObject(self.hdc, p);
            let d = radius * 2;
            RoundRect(self.hdc, r.x, r.y, r.x + r.w, r.y + r.h, d, d);
            SelectObject(self.hdc, ob);
            SelectObject(self.hdc, op);
            DeleteObject(p);
        }
    }

    /// Draws `s` with its top-left corner at `(x, y)` and returns its width.
    pub fn text(&mut self, font: HFONT, s: &str, x: i32, y: i32, c: u32) -> i32 {
        unsafe {
            let old = SelectObject(self.hdc, font);
            SetTextColor(self.hdc, c);
            let w = wide(s);
            let mut sz = SIZE { cx: 0, cy: 0 };
            GetTextExtentPoint32W(self.hdc, w.as_ptr(), (w.len() - 1) as i32, &mut sz);
            TextOutW(self.hdc, x, y, w.as_ptr(), (w.len() - 1) as i32);
            SelectObject(self.hdc, old);
            sz.cx
        }
    }

    pub fn text_w(&mut self, font: HFONT, s: &str) -> i32 {
        unsafe {
            let old = SelectObject(self.hdc, font);
            let w = wide(s);
            let mut sz = SIZE { cx: 0, cy: 0 };
            GetTextExtentPoint32W(self.hdc, w.as_ptr(), (w.len() - 1) as i32, &mut sz);
            SelectObject(self.hdc, old);
            sz.cx
        }
    }

    pub fn text_h(&mut self, font: HFONT) -> i32 {
        unsafe {
            let old = SelectObject(self.hdc, font);
            let mut tm = core::mem::zeroed::<TEXTMETRICW>();
            GetTextMetricsW(self.hdc, &mut tm);
            SelectObject(self.hdc, old);
            tm.tmHeight
        }
    }

    /// Draws `s` centred horizontally around `cx`.
    pub fn text_c(&mut self, font: HFONT, s: &str, cx: i32, y: i32, c: u32) {
        let w = self.text_w(font, s);
        self.text(font, s, cx - w / 2, y, c);
    }

    /// Draws `s` right-aligned to `rx`.
    pub fn text_r(&mut self, font: HFONT, s: &str, rx: i32, y: i32, c: u32) {
        let w = self.text_w(font, s);
        self.text(font, s, rx - w, y, c);
    }

    /// Single-line text vertically centred in `r`, clipped to `r`.
    pub fn text_clipped(&mut self, font: HFONT, s: &str, r: Rect, c: u32, align: u32) {
        let old = self.clip_to(r);
        unsafe {
            let oldf = SelectObject(self.hdc, font);
            SetTextColor(self.hdc, c);
            let mut rc = RECT { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h };
            let w = wide(s);
            DrawTextW(
                self.hdc,
                w.as_ptr(),
                (w.len() - 1) as i32,
                &mut rc,
                align | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
            );
            SelectObject(self.hdc, oldf);
        }
        self.restore_clip(old);
    }

    pub fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, c: u32) {
        unsafe {
            let b = self.brush(c);
            let p = self.pen(c, 1);
            let ob = SelectObject(self.hdc, b);
            let op = SelectObject(self.hdc, p);
            Ellipse(self.hdc, cx - rx, cy - ry, cx + rx, cy + ry);
            SelectObject(self.hdc, ob);
            SelectObject(self.hdc, op);
            DeleteObject(b);
            DeleteObject(p);
        }
    }

    /// Soft glow: concentric blended ellipses fading towards `bg`.
    pub fn glow(&mut self, cx: i32, cy: i32, radius: i32, c: u32, bg: u32, strength: f32) {
        let steps = 22;
        for i in (1..=steps).rev() {
            let t = i as f32 / steps as f32;
            let r = (radius as f32 * t) as i32;
            let k = (1.0 - t).powf(1.9) * strength;
            let col = blend(bg, c, (k * 0.55).min(1.0));
            self.ellipse(cx, cy, r, r, col);
        }
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32, w: i32) {
        unsafe {
            let p = self.pen(c, w);
            let op = SelectObject(self.hdc, p);
            MoveToEx(self.hdc, x0, y0, core::ptr::null_mut());
            LineTo(self.hdc, x1, y1);
            SelectObject(self.hdc, op);
            DeleteObject(p);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn contains(&self, p: (i32, i32)) -> bool {
        p.0 >= self.x && p.0 < self.x + self.w && p.1 >= self.y && p.1 < self.y + self.h
    }
    pub fn right(&self) -> i32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> i32 {
        self.y + self.h
    }
    pub fn cx(&self) -> i32 {
        self.x + self.w / 2
    }
    pub fn cy(&self) -> i32 {
        self.y + self.h / 2
    }
}

/// Font handles used across the UI. All are created once per DPI change.
pub struct Fonts {
    pub h1: HFONT,
    pub h2: HFONT,
    pub h3: HFONT,
    pub body: HFONT,
    pub small: HFONT,
    pub tiny: HFONT,
    pub num: HFONT,
    pub num_big: HFONT,
}

fn mkfont(size: i32, weight: i32, face: &str) -> HFONT {
    unsafe {
        CreateFontW(
            -size, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0,
            wide(face).as_ptr(),
        )
    }
}

pub fn make_fonts(dpi: f32) -> Fonts {
    let s = |v: f32| (v * dpi).round() as i32;
    Fonts {
        h1: mkfont(s(26.0), FW_SEMIBOLD, "Microsoft YaHei UI"),
        h2: mkfont(s(17.0), FW_SEMIBOLD, "Microsoft YaHei UI"),
        h3: mkfont(s(14.0), FW_SEMIBOLD, "Microsoft YaHei UI"),
        body: mkfont(s(13.5), FW_NORMAL, "Microsoft YaHei UI"),
        small: mkfont(s(12.0), FW_NORMAL, "Microsoft YaHei UI"),
        tiny: mkfont(s(10.5), FW_NORMAL, "Microsoft YaHei UI"),
        num: mkfont(s(15.0), FW_SEMIBOLD, "Segoe UI"),
        num_big: mkfont(s(30.0), FW_SEMIBOLD, "Segoe UI"),
    }
}