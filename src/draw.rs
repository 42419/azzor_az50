//! GDI drawing helpers.
use crate::sys::*;

#[derive(Clone, Copy)]
pub struct Canvas {
    pub hdc: HDC,
    pub w: i32,
    pub h: i32,
    pub dpi: f32,
    pub clip: (i32, i32, i32, i32),
}

impl Canvas {
    pub fn new(hdc: HDC, w: i32, h: i32, dpi: f32) -> Canvas {
        unsafe { SetBkMode(hdc, TRANSPARENT); }
        Canvas { hdc, w, h, dpi, clip: (0, 0, w, h) }
    }
    pub fn px(&self, v: f32) -> i32 { (v * self.dpi).round() as i32 }

    pub fn clip_to(&mut self, r: Rect) -> (i32, i32, i32, i32) {
        let old = self.clip;
        let n = (r.x.max(old.0), r.y.max(old.1), (r.x + r.w).min(old.2), (r.y + r.h).min(old.3));
        self.clip = n;
        old
    }
    pub fn restore_clip(&mut self, c: (i32, i32, i32, i32)) { self.clip = c; }

    fn brush(&self, c: u32) -> HBRUSH { unsafe { CreateSolidBrush(c) } }
    fn pen(&self, c: u32, w: i32) -> HPEN { unsafe { CreatePen(PS_SOLID, w, c) } }

    pub fn fill(&mut self, r: Rect, c: u32) {
        let rr = self.intersect(r);
        if rr.w <= 0 || rr.h <= 0 { return; }
        unsafe {
            let b = self.brush(c);
            let rc = RECT { left: rr.x, top: rr.y, right: rr.x + rr.w, bottom: rr.y + rr.h };
            FillRect(self.hdc, &rc, b);
            DeleteObject(b);
        }
    }
    pub fn intersect(&self, r: Rect) -> Rect {
        let x0 = r.x.max(self.clip.0);
        let y0 = r.y.max(self.clip.1);
        let x1 = (r.x + r.w).min(self.clip.2);
        let y1 = (r.y + r.h).min(self.clip.3);
        Rect { x: x0, y: y0, w: (x1 - x0).max(0), h: (y1 - y0).max(0) }
    }

    pub fn fill_round(&mut self, r: Rect, radius: i32, c: u32) {
        let rr = self.intersect(r);
        if rr.w <= 0 || rr.h <= 0 { return; }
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
    pub fn round_bordered(&mut self, r: Rect, radius: i32, bg: u32, border: u32) {
        self.fill_round(r, radius, border);
        self.fill_round(Rect { x: r.x + 1, y: r.y + 1, w: r.w - 2, h: r.h - 2 }, radius - 1, bg);
    }
    pub fn vgrad(&mut self, r: Rect, top: u32, bottom: u32) {
        let rr = self.intersect(r);
        if rr.w <= 0 || rr.h <= 0 { return; }
        for i in 0..rr.h {
            let t = if rr.h > 1 { i as f32 / (rr.h - 1) as f32 } else { 0.0 };
            let c = blend(top, bottom, t);
            self.fill(Rect { x: rr.x, y: rr.y + i, w: rr.w, h: 1 }, c);
        }
    }
    pub fn vgrad_round(&mut self, r: Rect, radius: i32, top: u32, bottom: u32) {
        // approximate rounded vertical gradient: clip by 3 slices
        let rad = radius.max(1);
        let h = r.h;
        let slice = rad.min(h / 2);
        self.vgrad(Rect { x: r.x + rad, y: r.y, w: r.w - rad * 2, h: h }, top, bottom);
        self.vgrad(Rect { x: r.x, y: r.y + rad, w: r.w, h: h - rad * 2 }, top, bottom);
        let _ = slice;
        for i in 0..rad {
            let t = i as f32 / rad as f32;
            let inset = (rad as f32 * (1.0 - (1.0 - t * t).sqrt())) as i32;
            let ct = blend(top, bottom, (i as f32) / (h.max(1) as f32));
            self.fill(Rect { x: r.x + rad - inset, y: r.y + i, w: r.w - 2 * (rad - inset), h: 1 }, ct);
            let cb = blend(top, bottom, 1.0 - (i as f32) / (h.max(1) as f32));
            self.fill(Rect { x: r.x + rad - inset, y: r.y + h - 1 - i, w: r.w - 2 * (rad - inset), h: 1 }, cb);
        }
    }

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
    pub fn text_at(&mut self, font: HFONT, s: &str, x: i32, y: i32, c: u32) { self.text(font, s, x, y, c); }
    pub fn text_c(&mut self, font: HFONT, s: &str, cx: i32, y: i32, c: u32) {
        let w = self.text_w(font, s);
        self.text(font, s, cx - w / 2, y, c);
    }
    pub fn text_r(&mut self, font: HFONT, s: &str, rx: i32, y: i32, c: u32) {
        let w = self.text_w(font, s);
        self.text(font, s, rx - w, y, c);
    }
    pub fn text_clipped(&mut self, font: HFONT, s: &str, r: Rect, c: u32, align: u32) {
        let old = self.clip_to(r);
        unsafe {
            let oldf = SelectObject(self.hdc, font);
            SetTextColor(self.hdc, c);
            let mut rc = RECT { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h };
            let w = wide(s);
            DrawTextW(self.hdc, w.as_ptr(), (w.len() - 1) as i32, &mut rc, align | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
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
    pub fn ring(&mut self, cx: i32, cy: i32, r_out: i32, r_in: i32, c: u32) {
        self.ellipse(cx, cy, r_out, r_out, c);
        // punch a hole: caller draws bg after; instead draw arc segments
        let _ = r_in;
    }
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
    pub fn poly(&mut self, pts: &[POINT], c: u32) {
        unsafe {
            let b = self.brush(c);
            let p = self.pen(c, 1);
            let ob = SelectObject(self.hdc, b);
            let op = SelectObject(self.hdc, p);
            Polygon(self.hdc, pts.as_ptr(), pts.len() as i32);
            SelectObject(self.hdc, ob);
            SelectObject(self.hdc, op);
            DeleteObject(b);
            DeleteObject(p);
        }
    }
    pub fn pie(&mut self, cx: i32, cy: i32, r: i32, start_deg: f32, sweep_deg: f32, c: u32) {
        let steps = ((sweep_deg.abs() / 3.0) as i32).max(2);
        let mut pts: Vec<POINT> = Vec::with_capacity(steps as usize + 2);
        pts.push(POINT { x: cx, y: cy });
        for i in 0..=steps {
            let a = (start_deg + sweep_deg * (i as f32 / steps as f32)).to_radians();
            pts.push(POINT { x: cx + (r as f32 * a.cos()) as i32, y: cy + (r as f32 * a.sin()) as i32 });
        }
        self.poly(&pts, c);
    }
    pub fn arc_ring(&mut self, cx: i32, cy: i32, r: i32, thick: i32, start_deg: f32, sweep_deg: f32, c: u32, bg: u32) {
        if sweep_deg.abs() < 0.5 { return; }
        let steps = ((sweep_deg.abs() / 1.5) as i32).max(2);
        let mut outer: Vec<POINT> = Vec::new();
        let mut inner: Vec<POINT> = Vec::new();
        for i in 0..=steps {
            let a = (start_deg + sweep_deg * (i as f32 / steps as f32)).to_radians();
            outer.push(POINT { x: cx + ((r) as f32 * a.cos()) as i32, y: cy + ((r) as f32 * a.sin()) as i32 });
            let ri = (r - thick).max(1);
            inner.push(POINT { x: cx + (ri as f32 * a.cos()) as i32, y: cy + (ri as f32 * a.sin()) as i32 });
        }
        inner.reverse();
        let mut all = outer;
        all.extend(inner);
        self.poly(&all, c);
        let _ = bg;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Rect { Rect { x, y, w, h } }
    pub fn contains(&self, p: (i32, i32)) -> bool {
        p.0 >= self.x && p.0 < self.x + self.w && p.1 >= self.y && p.1 < self.y + self.h
    }
    pub fn inset(&self, d: i32) -> Rect { Rect { x: self.x + d, y: self.y + d, w: self.w - d * 2, h: self.h - d * 2 } }
    pub fn pad(&self, l: i32, t: i32, r: i32, b: i32) -> Rect {
        Rect { x: self.x + l, y: self.y + t, w: self.w - l - r, h: self.h - t - b }
    }
    pub fn right(&self) -> i32 { self.x + self.w }
    pub fn bottom(&self) -> i32 { self.y + self.h }
    pub fn cx(&self) -> i32 { self.x + self.w / 2 }
    pub fn cy(&self) -> i32 { self.y + self.h / 2 }
}

pub struct Fonts {
    pub h1: HFONT,
    pub h2: HFONT,
    pub h3: HFONT,
    pub body: HFONT,
    pub small: HFONT,
    pub tiny: HFONT,
    pub mono: HFONT,
    pub num: HFONT,
    pub num_big: HFONT,
}

fn mkfont(size: i32, weight: i32, face: &str) -> HFONT {
    unsafe { CreateFontW(-size, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, wide(face).as_ptr()) }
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
        mono: mkfont(s(12.0), FW_NORMAL, "Consolas"),
        num: mkfont(s(15.0), FW_SEMIBOLD, "Segoe UI"),
        num_big: mkfont(s(30.0), FW_SEMIBOLD, "Segoe UI"),
    }
}
