//! 32bpp RGBA bitmaps with a small software bilinear resampler.
//!
//! Windows' AlphaBlend does support scaling, but wine (used for testing) and
//! some drivers mis-handle a scaled AC_SRC_ALPHA blit, so every bitmap is
//! resampled to the exact destination size in software first and then blitted
//! 1:1 - identical pixels on every machine.
use crate::draw::{Canvas, Rect};
use crate::png;
use crate::sys::*;

pub struct Bitmap {
    pub w: i32,
    pub h: i32,
    src: Vec<u32>,
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut core::ffi::c_void,
    cw: i32,
    ch: i32,
}

impl Bitmap {
    pub fn from_png(bytes: &[u8]) -> Option<Bitmap> {
        let img = png::decode(bytes)?;
        Some(Bitmap { w: img.w, h: img.h, src: img.px, dc: core::ptr::null_mut(),
            bmp: core::ptr::null_mut(), bits: core::ptr::null_mut(), cw: 0, ch: 0 })
    }

    pub fn size(&self) -> (i32, i32) { (self.w, self.h) }

    /// Make sure the backing DIB matches (w,h), resampling if needed.
    fn ensure(&mut self, w: i32, h: i32) {
        unsafe {
            if self.dc.is_null() {
                let screen = GetDC(core::ptr::null_mut());
                self.dc = CreateCompatibleDC(screen);
                ReleaseDC(core::ptr::null_mut(), screen);
            }
            if self.cw == w && self.ch == h && !self.bmp.is_null() { return; }
            if !self.bmp.is_null() { DeleteObject(self.bmp); self.bmp = core::ptr::null_mut(); }
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: core::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: 0,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [0; 3],
            };
            let mut bits: *mut core::ffi::c_void = core::ptr::null_mut();
            let bmp = CreateDIBSection(self.dc, &bi, 0, &mut bits, core::ptr::null_mut(), 0);
            if bmp.is_null() || bits.is_null() { self.cw = 0; self.ch = 0; return; }
            self.bmp = bmp;
            self.bits = bits;
            self.cw = w;
            self.ch = h;
            SelectObject(self.dc, self.bmp);
            self.resample(w, h);
            GdiFlush();
        }
    }


    fn resample(&mut self, dw: i32, dh: i32) {
        let (sw, sh) = (self.w, self.h);
        let dst = unsafe { core::slice::from_raw_parts_mut(self.bits as *mut u32, (dw * dh) as usize) };
        if dw == sw && dh == sh {
            dst.copy_from_slice(&self.src);
            return;
        }
        let xs: Vec<(i32, i32, f32)> = (0..dw).map(|x| {
            let fx = ((x as f32 + 0.5) * sw as f32 / dw as f32 - 0.5).max(0.0);
            let x0 = fx as i32;
            let x1 = (x0 + 1).min(sw - 1);
            (x0, x1, fx - x0 as f32)
        }).collect();
        for y in 0..dh {
            let fy = ((y as f32 + 0.5) * sh as f32 / dh as f32 - 0.5).max(0.0);
            let y0 = fy as i32;
            let y1 = (y0 + 1).min(sh - 1);
            let ty = fy - y0 as f32;
            let r0 = (y0 * sw) as usize;
            let r1 = (y1 * sw) as usize;
            let row = (y * dw) as usize;
            for x in 0..dw {
                let (x0, x1, tx) = xs[x as usize];
                let p00 = self.src[r0 + x0 as usize];
                let p10 = self.src[r0 + x1 as usize];
                let p01 = self.src[r1 + x0 as usize];
                let p11 = self.src[r1 + x1 as usize];
                let mut out = 0u32;
                for shift in [0u32, 8, 16, 24] {
                    let c00 = ((p00 >> shift) & 0xFF) as f32;
                    let c10 = ((p10 >> shift) & 0xFF) as f32;
                    let c01 = ((p01 >> shift) & 0xFF) as f32;
                    let c11 = ((p11 >> shift) & 0xFF) as f32;
                    let top = c00 + (c10 - c00) * tx;
                    let bot = c01 + (c11 - c01) * tx;
                    let v = (top + (bot - top) * ty).round().clamp(0.0, 255.0) as u32;
                    out |= v << shift;
                }
                dst[row + x as usize] = out;
            }
        }
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            if !self.bmp.is_null() { DeleteObject(self.bmp); }
            if !self.dc.is_null() { DeleteDC(self.dc); }
        }
    }
}

impl Canvas {
    pub fn blit(&mut self, r: Rect, b: &mut Bitmap) {
        let rr = self.intersect(r);
        if rr.w <= 0 || rr.h <= 0 { return; }
        b.ensure(r.w, r.h);
        if b.bmp.is_null() { return; }
        unsafe {
            AlphaBlend(self.hdc, r.x, r.y, r.w, r.h, b.dc, 0, 0, r.w, r.h,
                BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA });
        }
    }
}
