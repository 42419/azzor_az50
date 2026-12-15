#![windows_subsystem = "windows"]
mod asset;
mod bitmap;
mod device;
mod draw;
mod hid;
mod model;
mod png;
mod selftest;
mod sys;
mod theme;
mod ui;

use core::ffi::c_void;
use draw::*;
use model::*;
use sys::*;
use ui::App;

static mut APP: *mut App = core::ptr::null_mut();
static mut HWND_G: HWND = core::ptr::null_mut();
static mut MEMDC: HDC = core::ptr::null_mut();
static mut MEMBMP: HBITMAP = core::ptr::null_mut();
static mut MEMW: i32 = 0;
static mut MEMH: i32 = 0;

const TIMER_STATUS: usize = 1;
const TIMER_ANIM: usize = 2;

fn app() -> &'static mut App { unsafe { &mut *APP } }

extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                let dpi = {
                    let d = GetDpiForWindow(h);
                    if d == 0 { 96.0 } else { d as f32 / 96.0 }
                };
                let mut a = Box::new(App::new(dpi));
                APP = Box::into_raw(a);
                HWND_G = h;
                let _ = SetTimer(h, TIMER_STATUS, 2000, core::ptr::null());
                let _ = SetTimer(h, TIMER_ANIM, 90, core::ptr::null());
                // try connect immediately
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
                let mut again = false;
                let hdc = BeginPaint(h, &mut ps);
                let mut rc: RECT = core::mem::zeroed();
                GetClientRect(h, &mut rc);
                let w = rc.right - rc.left;
                let hh = rc.bottom - rc.top;
                if w > 0 && hh > 0 {
                    if MEMDC.is_null() || MEMW != w || MEMH != hh {
                        if !MEMBMP.is_null() { DeleteObject(MEMBMP); }
                        if MEMDC.is_null() { MEMDC = CreateCompatibleDC(hdc); }
                        MEMBMP = CreateCompatibleBitmap(hdc, w, hh);
                        SelectObject(MEMDC, MEMBMP);
                        MEMW = w;
                        MEMH = hh;
                    }
                    let a = app();
                    let dpi = if GetDpiForWindow(h) == 0 { 96.0 } else { GetDpiForWindow(h) as f32 / 96.0 };
                    if (a.dpi - dpi).abs() > 0.01 {
                        a.dpi = dpi;
                        a.f = make_fonts(dpi);
                    }
                    let mut cv = Canvas::new(MEMDC, w, hh, a.dpi);
                    a.paint(&mut cv);
                    BitBlt(hdc, 0, 0, w, hh, MEMDC, 0, 0, SRCCOPY);
                    if a.repaint { a.repaint = false; again = true; }
                }
                EndPaint(h, &ps);
                if again { InvalidateRect(h, core::ptr::null(), 0); }
                0
            }
            WM_MOUSEMOVE => {
                let x = (lp & 0xFFFF) as i16 as i32;
                let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
                let a = app();
                if a.mouse != (x, y) {
                    a.mouse = (x, y);
                    InvalidateRect(h, core::ptr::null(), 0);
                }
                0
            }
            WM_LBUTTONDOWN => {
                let a = app();
                let x = (lp & 0xFFFF) as i16 as i32;
                let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
                a.mouse = (x, y);
                a.down = true;
                a.clicked = true;
                a.clicks += 1;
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
                        let name = key_name(vk);
                        if let Some(m) = a.s.macros.get_mut(a.sel_macro) {
                            m.actions.push(Action { kind: ActKind::KeyDown, code: vk as u16, delay: 0, vk_name: name.clone() });
                            m.actions.push(Action { kind: ActKind::KeyUp, code: vk as u16, delay: 20, vk_name: name });
                        }
                    }
                    InvalidateRect(h, core::ptr::null(), 0);
                }
                0
            }
            WM_TIMER => {
                let a = app();
                if wp == TIMER_STATUS {
                    if a.link.is_connected() {
                        a.link.refresh();
                        InvalidateRect(h, core::ptr::null(), 0);
                    }
                } else if wp == TIMER_ANIM {
                    let animating = (a.page == ui::Page::Lighting || a.page == ui::Page::Device) && a.s.led_effect != 1 && a.s.led_effect != 0;
                    if animating { InvalidateRect(h, core::ptr::null(), 0); }
                }
                0
            }
            WM_SETCURSOR => {
                let a = app();
                let arrow = LoadCursorW(core::ptr::null_mut(), IDC_ARROW);
                let hand = LoadCursorW(core::ptr::null_mut(), IDC_HAND);
                let is_hot = a.hot != 0;
                SetCursor(if is_hot { hand } else { arrow });
                1
            }
            WM_GETMINMAXINFO => {
                let mmi = lp as *mut MINMAXINFO;
                (*mmi).ptMinTrackSize = POINT { x: 1080, y: 720 };
                0
            }
            WM_DESTROY => {
                let a = app();
                save(&a.s);
                a.link.disconnect();
                PostQuitMessage(0);
                0
            }
            WM_CLOSE => {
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

fn key_name(vk: u32) -> String {
    unsafe {
        let sc = MapVirtualKeyW(vk, 0) << 16;
        let mut buf = [0u16; 64];
        let n = GetKeyNameTextW(sc as i32, buf.as_mut_ptr(), 64);
        if n > 0 { return String::from_utf16_lossy(&buf[..n as usize]); }
    }
    format!("VK{:02X}", vk)
}

pub fn main() {
    if std::env::var("AZZOR_SELFTEST").is_ok() {
        std::process::exit(selftest::run());
    }
    unsafe { WinMain(GetModuleHandleW(core::ptr::null()), core::ptr::null_mut(), core::ptr::null(), 0); }
}

pub extern "system" fn WinMain(_i: HINSTANCE, _p: HINSTANCE, _c: *const u8, _s: i32) -> i32 {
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
            hIcon: LoadIconW(hinst, 1 as *const u16),
            hCursor: LoadCursorW(core::ptr::null_mut(), IDC_ARROW),
            hbrBackground: CreateSolidBrush(rgb(9, 11, 15)),
            lpszMenuName: core::ptr::null(),
            lpszClassName: cls.as_ptr(),
            hIconSm: LoadIconW(hinst, 1 as *const u16),
        };
        if RegisterClassExW(&wc) == 0 { return 1; }
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        // desired client area
        let mut cw = 1180i32;
        let mut chh = 780i32;
        if sw < cw + 40 { cw = sw - 40; }
        if sh < chh + 80 { chh = sh - 90; }
        let mut rc = RECT { left: 0, top: 0, right: cw, bottom: chh };
        AdjustWindowRectEx(&mut rc, WS_OVERLAPPEDWINDOW, 0, 0);
        let w = rc.right - rc.left;
        let h = rc.bottom - rc.top;
        let x = (sw - w) / 2;
        let y = (sh - h) / 2 - 10;
        let hwnd = CreateWindowExW(0, cls.as_ptr(), title.as_ptr(),
            WS_OVERLAPPEDWINDOW, x, y, w, h,
            core::ptr::null_mut(), core::ptr::null_mut(), hinst, core::ptr::null_mut());
        if hwnd.is_null() { return 1; }
        // dark titlebar + rounded corners (Win11)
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
        0
    }
}
