//! Immediate-mode UI: state, layout tokens and page dispatch.
//!
//! The window owns a single [`App`]; every frame `App::paint` redraws the whole
//! client area from state (there is no retained widget tree). Input arrives
//! through the `mouse` / `clicked` / `wheel` fields, which also lets the
//! self-test drive the real UI without a window.

mod chrome;
mod mouse_view;
mod page_advanced;
mod page_buttons;
mod page_device;
mod page_dpi;
mod page_lighting;
mod page_macros;
mod widgets;

use crate::asset::MOUSE_PNG;
use crate::bitmap::Bitmap;
use crate::device::Link;
use crate::draw::*;
use crate::model::*;
use crate::sys::*;
use crate::theme::Theme;
use crate::util::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Device,
    Dpi,
    Lighting,
    Buttons,
    Macros,
    Advanced,
}

/// Sidebar navigation entries: page, Chinese label, English caption.
pub const NAV: &[(Page, &str, &str)] = &[
    (Page::Device, "设备", "DEVICE"),
    (Page::Dpi, "DPI", "SENSITIVITY"),
    (Page::Lighting, "灯效", "LIGHTING"),
    (Page::Buttons, "按键", "BUTTONS"),
    (Page::Macros, "宏", "MACROS"),
    (Page::Advanced, "高级", "ADVANCED"),
];

/// Logical (96 DPI) layout tokens shared by every page.
pub(crate) const PAGE_PAD: f32 = 24.0;
pub(crate) const COL_GAP: f32 = 16.0;
pub(crate) const CARD_RADIUS: f32 = 16.0;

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
    pub c: Canvas,
    pub sel_dpi_color: usize,
    pub repaint: bool,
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
            c: Canvas::new(core::ptr::null_mut(), 1, 1),
            sel_dpi_color: 0,
            repaint: false,
            paints: 0,
            mouse_img: Bitmap::from_png(MOUSE_PNG),
        }
    }

    /// Scales a logical pixel value to device pixels for the current DPI.
    pub fn px(&self, v: f32) -> i32 {
        (v * self.dpi).round() as i32
    }

    pub fn toast(&mut self, s: &str) {
        unsafe {
            self.toast = Some((s.to_string(), GetTickCount64()));
        }
    }

    /// Splits a content rect into the standard padded two-column layout.
    pub(crate) fn columns(&self, r: Rect, left_w: i32) -> (Rect, Rect) {
        let pad = self.px(PAGE_PAD);
        let gap = self.px(COL_GAP);
        let left = Rect::new(r.x + pad, r.y + pad, left_w, r.h - pad * 2);
        let right = Rect::new(
            left.right() + gap,
            r.y + pad,
            r.right() - pad - left.right() - gap,
            r.h - pad * 2,
        );
        (left, right)
    }

    /// Draws one complete frame into `c`.
    pub fn paint(&mut self, c: &mut Canvas) {
        self.c = *c;
        self.paints += 1;
        self.hot = 0;
        self.anim += 0.05;
        if self.anim > 1000.0 {
            self.anim = 0.0;
        }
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
        if self.confirm_reset {
            self.draw_reset_dialog();
        }
        if self.clicked || self.wheel != 0 {
            self.repaint = true;
        }
        self.clicked = false;
        self.wheel = 0;
        *c = self.c;
    }
}