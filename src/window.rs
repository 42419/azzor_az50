//! Win32 window shell: registration, message loop and the paint cycle.

use crate::draw::{make_fonts, Canvas};
use crate::model::*;
use crate::sys::*;
use crate::ui::{App, Page};
use crate::util::rgb;
use core::ffi::c_void;

static mut APP: *mut App = core::ptr::null_mut();
static mut MEMDC: HDC = core::ptr::null_mut();
static mut MEMBMP: HBITMAP = core::ptr::null_mut();
static mut MEMW: i32 = 0;
static mut MEMH: i32 = 0;

const TIMER_STATUS: usize = 1;
const TIMER_ANIM: usize = 2;
const TIMER_STATUS_MS: u32 = 2000;
const TIMER_ANIM_MS: u32 = 90;

/// Numeric resource id (RT_GROUP_ICON = 1) passed as `MAKEINTRESOURCE`.
const ICON_RESOURCE: *const u16 = core::ptr::without_provenance(1);

const CLIENT_W: i32 = 1180;
const CLIENT_H: i32 = 780;
const MIN_TRACK_W: i32 = 1080;
const MIN_TRACK_H: i32 = 720;

fn app() -> &'static mut App {
    unsafe { &mut *APP }
}

fn window_dpi(h: HWND) -> f32 {
    let d = unsafe { GetDpiForWindow(h) };
    if d == 0 {
        96.0
    } else {
        d as f32 / 96.0
    }
}

fn mouse_xy(lp: LPARAM) -> (i32, i32) {
    let x = (lp & 0xFFFF) as i16 as i32;
    let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
    (x, y)
}

/// Paints the UI into the back buffer and blits it to `hdc`.
/// Returns `true` when another frame is already requested.
unsafe fn paint_frame(h: HWND, hdc: HDC) -> bool {
    let mut rc: RECT = core::mem::zeroed();
    GetClientRect(h, &mut rc);
    let w = rc.right - rc.left;
    let hh = rc.bottom - rc.top;
    if w <= 0 || hh <= 0 {
        return false;
    }
    if MEMDC.is_null() || MEMW != w || MEMH != hh {
        if !MEMBMP.is_null() {
            DeleteObject(MEMBMP);
        }
        if MEMDC.is_null() {
            MEMDC = CreateCompatibleDC(hdc);
        }
        MEMBMP = CreateCompatibleBitmap(hdc, w, hh);
        SelectObject(MEMDC, MEMBMP);
        MEMW = w;
        MEMH = hh;
    }
    let a = app();
    let dpi = window_dpi(h);
    if (a.dpi - dpi).abs() > 0.01 {
        a.dpi = dpi;
        a.f = make_fonts(dpi);
    }
    let mut cv = Canvas::new(MEMDC, w, hh);
    a.paint(&mut cv);
    BitBlt(hdc, 0, 0, w, hh, MEMDC, 0, 0, SRCCOPY);
    let again = a.repaint;
    a.repaint = false;
    again
}

unsafe fn on_timer(h: HWND, id: usize) {
    let a = app();
    if id == TIMER_STATUS {
        if a.link.is_connected() {
            a.link.refresh();
            InvalidateRect(h, core::ptr::null(), 0);
        }
    } else if id == TIMER_ANIM {
        let animating = (a.page == Page::Lighting || a.page == Page::Device)
            && a.s.led_effect != 1
            && a.s.led_effect != 0;
        if animating {
            InvalidateRect(h, core::ptr::null(), 0);
        }
    }
}

extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                let dpi = window_dpi(h);
                APP = Box::into_raw(Box::new(App::new(dpi)));
                let _ = SetTimer(h, TIMER_STATUS, TIMER_STATUS_MS, core::ptr::null());
                let _ = SetTimer(h, TIMER_ANIM, TIMER_ANIM_MS, core::ptr::null());
                // try to connect immediately
                let _ = app().link.connect();
                if app().link.is_connected() {
                    app().toast("设备已连接");
                }
                0
            }
            WM_SIZE => {
                InvalidateRect(h, core::ptr::null(), 0);
                0
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = core::mem::zeroed();
                let hdc = BeginPaint(h, &mut ps);
                let again = paint_frame(h, hdc);
                EndPaint(h, &ps);
                if again {
                    InvalidateRect(h, core::ptr::null(), 0);
                }
                0
            }
            WM_MOUSEMOVE => {
                let xy = mouse_xy(lp);
                let a = app();
                if a.mouse != xy {
                    a.mouse = xy;
                    InvalidateRect(h, core::ptr::null(), 0);
                }
                0
            }
            WM_LBUTTONDOWN => {
                let a = app();
                a.mouse = mouse_xy(lp);
                a.down = true;
                a.clicked = true;
                SetCapture(h);
                InvalidateRect(h, core::ptr::null(), 0);
                0
            }
            WM_LBUTTONUP => {
                let a = app();
                a.down = false;
                a.active = 0;
                a.drag = 0;
                ReleaseCapture();
                InvalidateRect(h, core::ptr::null(), 0);
                0
            }
            WM_MOUSEWHEEL => {
                let delta = ((wp >> 16) & 0xFFFF) as i16 as i32 / 120;
                let a = app();
                a.wheel = delta;
                InvalidateRect(h, core::ptr::null(), 0);
                0
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let vk = wp as u32;
                let a = app();
                if a.capturing {
                    if vk == 27 {
                        a.capturing = false;
                        a.toast("录制结束");
                    } else {
                        let name = vk_name(vk);
                        if let Some(m) = a.s.macros.get_mut(a.sel_macro) {
                            m.actions.push(Action {
                                kind: ActKind::KeyDown,
                                code: vk as u16,
                                delay: 0,
                                vk_name: name.clone(),
                            });
                            m.actions.push(Action {
                                kind: ActKind::KeyUp,
                                code: vk as u16,
                                delay: 20,
                                vk_name: name,
                            });
                        }
                    }
                    InvalidateRect(h, core::ptr::null(), 0);
                }
                0
            }
            WM_TIMER => {
                on_timer(h, wp);
                0
            }
            WM_SETCURSOR => {
                let a = app();
                let arrow = LoadCursorW(core::ptr::null_mut(), IDC_ARROW);
                let hand = LoadCursorW(core::ptr::null_mut(), IDC_HAND);
                SetCursor(if a.hot != 0 { hand } else { arrow });
                1
            }
            WM_GETMINMAXINFO => {
                let mmi = lp as *mut MINMAXINFO;
                (*mmi).ptMinTrackSize = POINT { x: MIN_TRACK_W, y: MIN_TRACK_H };
                0
            }
            WM_DESTROY | WM_CLOSE => {
                let a = app();
                save(&a.s);
                a.link.disconnect();
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(h, msg, wp, lp),
        }
    }
}

/// Creates the main window and runs the message loop until it closes.
pub fn run() {
    unsafe {
        SetProcessDPIAware();
        let hinst = GetModuleHandleW(core::ptr::null());
        let cls = wide("AZZOR_UI");
        let title = wide("AZZOR AZ50");
        let wc = WNDCLASSEXW {
            cbSize: core::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: wndproc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: LoadIconW(hinst, ICON_RESOURCE),
            hCursor: LoadCursorW(core::ptr::null_mut(), IDC_ARROW),
            hbrBackground: CreateSolidBrush(rgb(9, 11, 15)),
            lpszMenuName: core::ptr::null(),
            lpszClassName: cls.as_ptr(),
            hIconSm: LoadIconW(hinst, ICON_RESOURCE),
        };
        if RegisterClassExW(&wc) == 0 {
            return;
        }
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        // desired client area, clamped so the window fits small screens
        let mut cw = CLIENT_W;
        let mut chh = CLIENT_H;
        if sw < cw + 40 {
            cw = sw - 40;
        }
        if sh < chh + 80 {
            chh = sh - 90;
        }
        let mut rc = RECT { left: 0, top: 0, right: cw, bottom: chh };
        AdjustWindowRectEx(&mut rc, WS_OVERLAPPEDWINDOW, 0, 0);
        let w = rc.right - rc.left;
        let h = rc.bottom - rc.top;
        let x = (sw - w) / 2;
        let y = (sh - h) / 2 - 10;
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            x,
            y,
            w,
            h,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            hinst,
            core::ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        // dark title bar + rounded corners (Windows 11)
        let dark: i32 = 1;
        DwmSetWindowAttribute(hwnd, 20, &dark as *const i32 as *const c_void, 4);
        let corner: i32 = 2;
        DwmSetWindowAttribute(hwnd, 33, &corner as *const i32 as *const c_void, 4);
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let mut msg: MSG = core::mem::zeroed();
        while GetMessageW(&mut msg, core::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}