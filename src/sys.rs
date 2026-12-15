//! Minimal Win32 FFI layer (no external crates).
//!
//! Type and constant names follow the Windows SDK spelling (`HWND`, `HDC`, …).
#![allow(clippy::upper_case_acronyms)]
#![allow(non_snake_case, dead_code, non_camel_case_types)]

use core::ffi::c_void;

pub type HWND = *mut c_void;
pub type HDC = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMENU = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HPEN = *mut c_void;
pub type HFONT = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HRGN = *mut c_void;
pub type HANDLE = *mut c_void;
pub type LPVOID = *mut c_void;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct POINT { pub x: i32, pub y: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RECT { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC, pub fErase: i32, pub rcPaint: RECT,
    pub fRestore: i32, pub fIncUpdate: i32, pub rgbReserved: [u8; 32],
}
#[repr(C)]
pub struct MSG {
    pub hwnd: HWND, pub message: u32, pub wParam: WPARAM, pub lParam: LPARAM,
    pub time: u32, pub pt: POINT,
}
#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32, pub style: u32, pub lpfnWndProc: WNDPROC, pub cbClsExtra: i32,
    pub cbWndExtra: i32, pub hInstance: HINSTANCE, pub hIcon: HICON, pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH, pub lpszMenuName: *const u16, pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}
pub type WNDPROC = extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub biSize: u32, pub biWidth: i32, pub biHeight: i32, pub biPlanes: u16,
    pub biBitCount: u16, pub biCompression: u32, pub biSizeImage: u32,
    pub biXPelsPerMeter: i32, pub biYPelsPerMeter: i32, pub biClrUsed: u32, pub biClrImportant: u32,
}
#[repr(C)]
pub struct BITMAPINFO { pub bmiHeader: BITMAPINFOHEADER, pub bmiColors: [u32; 3] }

pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
pub const WS_VISIBLE: u32 = 0x10000000;
pub const WS_CHILD: u32 = 0x40000000;
pub const WS_POPUP: u32 = 0x80000000;
pub const WS_EX_LAYERED: u32 = 0x00080000;
pub const CS_HREDRAW: u32 = 2;
pub const CS_VREDRAW: u32 = 1;
pub const CW_USEDEFAULT: i32 = -2147483648i32;
pub const SW_SHOW: i32 = 5;
pub const SW_MINIMIZE: i32 = 6;
pub const SW_HIDE: i32 = 0;
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_QUIT: u32 = 0x0012;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_GETMINMAXINFO: u32 = 0x0024;
pub const WM_DPICHANGED: u32 = 0x02E0;
pub const WM_APP: u32 = 0x8000;
pub const WM_NCHITTEST: u32 = 0x0084;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_CAPTURECHANGED: u32 = 0x0215;
pub const HTCAPTION: isize = 2;
pub const HTCLIENT: isize = 1;
pub const IDC_ARROW: *const u16 = 32512 as *const u16;
pub const IDC_HAND: *const u16 = 32649 as *const u16;
pub const COLOR_WINDOW: u32 = 5;
pub const TRANSPARENT: i32 = 1;
pub const DT_LEFT: u32 = 0;
pub const DT_CENTER: u32 = 1;
pub const DT_RIGHT: u32 = 2;
pub const DT_VCENTER: u32 = 4;
pub const DT_SINGLELINE: u32 = 0x20;
pub const DT_NOPREFIX: u32 = 0x800;
pub const DT_WORDBREAK: u32 = 0x10;
pub const PS_SOLID: i32 = 0;
pub const FW_NORMAL: i32 = 400;
pub const FW_SEMIBOLD: i32 = 600;
pub const FW_BOLD: i32 = 700;
pub const DEFAULT_CHARSET: u32 = 1;
pub const CLEARTYPE_QUALITY: u32 = 5;
pub const ANTIALIASED_QUALITY: u32 = 4;
pub const SRCCOPY: u32 = 0x00CC0020;
pub const CAPTUREBLT: u32 = 0x40000000;
pub const SPI_GETWORKAREA: u32 = 0x0030;
pub const GWL_STYLE: i32 = -16;
#[repr(C)]
pub struct MINMAXINFO { pub ptReserved: POINT, pub ptMaxSize: POINT, pub ptMaxPosition: POINT, pub ptMinTrackSize: POINT, pub ptMaxTrackSize: POINT }
pub const GWL_EXSTYLE: i32 = -20;

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(c: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(ex: u32, cls: *const u16, title: *const u16, style: u32,
        x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: HMENU, inst: HINSTANCE, param: LPVOID) -> HWND;
    pub fn DefWindowProcW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn ShowWindow(h: HWND, cmd: i32) -> i32;
    pub fn UpdateWindow(h: HWND) -> i32;
    pub fn GetMessageW(m: *mut MSG, h: HWND, min: u32, max: u32) -> i32;
    pub fn TranslateMessage(m: *const MSG) -> i32;
    pub fn DispatchMessageW(m: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(code: i32);
    pub fn InvalidateRect(h: HWND, r: *const RECT, erase: i32) -> i32;
    pub fn BeginPaint(h: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(h: HWND, ps: *const PAINTSTRUCT) -> i32;
    pub fn GetClientRect(h: HWND, r: *mut RECT) -> i32;
    pub fn GetDC(h: HWND) -> HDC;
    pub fn AdjustWindowRectEx(r: *mut RECT, style: u32, menu: i32, ex: u32) -> i32;
    pub fn ReleaseDC(h: HWND, dc: HDC) -> i32;
    pub fn GetWindowRect(h: HWND, r: *mut RECT) -> i32;
    pub fn FillRect(hdc: HDC, r: *const RECT, b: HBRUSH) -> i32;
    pub fn SetTimer(h: HWND, id: usize, ms: u32, f: *const c_void) -> usize;
    pub fn KillTimer(h: HWND, id: usize) -> i32;
    pub fn SetCapture(h: HWND) -> HWND;
    pub fn ReleaseCapture() -> i32;
    pub fn GetCursorPos(p: *mut POINT) -> i32;
    pub fn ScreenToClient(h: HWND, p: *mut POINT) -> i32;
    pub fn ClientToScreen(h: HWND, p: *mut POINT) -> i32;
    pub fn LoadCursorW(i: HINSTANCE, name: *const u16) -> HCURSOR;
    pub fn SetCursor(c: HCURSOR) -> HCURSOR;
    pub fn SetWindowTextW(h: HWND, s: *const u16) -> i32;
    pub fn MessageBoxW(h: HWND, text: *const u16, cap: *const u16, flags: u32) -> i32;
    pub fn GetSystemMetrics(i: i32) -> i32;
    pub fn SystemParametersInfoW(a: u32, b: u32, c: *mut c_void, d: u32) -> i32;
    pub fn SetWindowPos(h: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    pub fn PostMessageW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> i32;
    pub fn SetForegroundWindow(h: HWND) -> i32;
    pub fn GetAsyncKeyState(vk: i32) -> i16;
    pub fn GetKeyState(vk: i32) -> i16;
    pub fn MapVirtualKeyW(code: u32, map: u32) -> u32;
    pub fn GetKeyboardLayout(id: u32) -> HKL;
    pub fn ToUnicodeEx(vk: u32, sc: u32, state: *const u8, buf: *mut u16, cch: i32, flags: u32, hkl: HKL) -> i32;
    pub fn GetKeyNameTextW(l: i32, buf: *mut u16, n: i32) -> i32;
    pub fn GetSysColor(i: i32) -> u32;
    pub fn SetWindowLongPtrW(h: HWND, i: i32, v: isize) -> isize;
    pub fn GetWindowLongPtrW(h: HWND, i: i32) -> isize;
    pub fn IsIconic(h: HWND) -> i32;
    pub fn OpenClipboard(h: HWND) -> i32;
    pub fn EmptyClipboard() -> i32;
    pub fn SetClipboardData(fmt: u32, mem: HANDLE) -> HANDLE;
    pub fn CloseClipboard() -> i32;
    pub fn DrawTextW(hdc: HDC, s: *const u16, n: i32, r: *mut RECT, f: u32) -> i32;
    pub fn LoadIconW(h: HINSTANCE, name: *const u16) -> HICON;
    pub fn SetProcessDPIAware() -> i32;
    pub fn SetThreadDpiAwarenessContext(c: isize) -> isize;
    pub fn GetDpiForWindow(h: HWND) -> u32;
    pub fn TrackMouseEvent(t: *mut c_void) -> i32;
}
pub type HKL = *mut c_void;

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn CreateCompatibleBitmap(hdc: HDC, w: i32, h: i32) -> HBITMAP;
    pub fn SelectObject(hdc: HDC, o: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(o: HGDIOBJ) -> i32;
    pub fn DeleteDC(hdc: HDC) -> i32;
    pub fn BitBlt(d: HDC, x: i32, y: i32, w: i32, h: i32, s: HDC, sx: i32, sy: i32, rop: u32) -> i32;
    pub fn CreateSolidBrush(c: u32) -> HBRUSH;
    pub fn CreatePen(style: i32, w: i32, c: u32) -> HPEN;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetBkColor(hdc: HDC, c: u32) -> u32;
    pub fn SetTextColor(hdc: HDC, c: u32) -> u32;
    pub fn TextOutW(hdc: HDC, x: i32, y: i32, s: *const u16, n: i32) -> i32;
    pub fn CreateFontW(h: i32, w: i32, esc: i32, ori: i32, weight: i32, italic: u32, under: u32,
        strike: u32, charset: u32, outprec: u32, clipprec: u32, quality: u32, pitch: u32, face: *const u16) -> HFONT;
    pub fn GetTextExtentPoint32W(hdc: HDC, s: *const u16, n: i32, sz: *mut SIZE) -> i32;
    pub fn GetTextMetricsW(hdc: HDC, tm: *mut TEXTMETRICW) -> i32;
    pub fn RoundRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    pub fn Ellipse(hdc: HDC, l: i32, t: i32, r: i32, b: i32) -> i32;
    pub fn Rectangle(hdc: HDC, l: i32, t: i32, r: i32, b: i32) -> i32;
    pub fn Polygon(hdc: HDC, pts: *const POINT, n: i32) -> i32;
    pub fn Polyline(hdc: HDC, pts: *const POINT, n: i32) -> i32;
    pub fn MoveToEx(hdc: HDC, x: i32, y: i32, old: *mut POINT) -> i32;
    pub fn LineTo(hdc: HDC, x: i32, y: i32) -> i32;
    pub fn Arc(hdc: HDC, l: i32, t: i32, r: i32, b: i32, xs: i32, ys: i32, xe: i32, ye: i32) -> i32;
    pub fn SetPixel(hdc: HDC, x: i32, y: i32, c: u32) -> u32;
    pub fn GetPixel(hdc: HDC, x: i32, y: i32) -> u32;
    pub fn Pie(hdc: HDC, l: i32, t: i32, r: i32, b: i32, xs: i32, ys: i32, xe: i32, ye: i32) -> i32;
    pub fn CreateDIBSection(hdc: HDC, bmi: *const BITMAPINFO, usage: u32, bits: *mut *mut c_void, sec: HANDLE, off: u32) -> HBITMAP;
    pub fn GdiFlush() -> i32;
    pub fn GetStockObject(i: i32) -> HGDIOBJ;
}
#[repr(C)]
pub struct SIZE { pub cx: i32, pub cy: i32 }
#[repr(C)]
pub struct TEXTMETRICW {
    pub tmHeight: i32, pub tmAscent: i32, pub tmDescent: i32, pub tmInternalLeading: i32,
    pub tmExternalLeading: i32, pub tmAveCharWidth: i32, pub tmMaxCharWidth: i32,
    pub tmWeight: i32, pub tmOverhang: i32, pub tmDigitizedAspectX: i32, pub tmDigitizedAspectY: i32,
    pub tmFirstChar: u16, pub tmLastChar: u16, pub tmDefaultChar: u16, pub tmBreakChar: u16,
    pub tmItalic: u8, pub tmUnderlined: u8, pub tmStruckOut: u8, pub tmPitchAndFamily: u8, pub tmCharSet: u8,
}

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmSetWindowAttribute(h: HWND, attr: u32, val: *const c_void, size: u32) -> i32;
    pub fn DwmExtendFrameIntoClientArea(h: HWND, m: *const c_void) -> i32;
    pub fn DwmIsCompositionEnabled(pf: *mut i32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(n: *const u16) -> HINSTANCE;
    pub fn CreateFileW(path: *const u16, access: u32, share: u32, sec: *mut c_void,
        disp: u32, flags: u32, tmpl: HANDLE) -> HANDLE;
    pub fn ReadFile(h: HANDLE, buf: *mut c_void, n: u32, read: *mut u32, ov: *mut c_void) -> i32;
    pub fn WriteFile(h: HANDLE, buf: *const c_void, n: u32, written: *mut u32, ov: *mut c_void) -> i32;
    pub fn CloseHandle(h: HANDLE) -> i32;
    pub fn GetLastError() -> u32;
    pub fn CreateEventW(a: *mut c_void, manual: i32, init: i32, name: *const u16) -> HANDLE;
    pub fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
    pub fn SetEvent(h: HANDLE) -> i32;
    pub fn ResetEvent(h: HANDLE) -> i32;
    pub fn GetOverlappedResult(h: HANDLE, ov: *mut c_void, n: *mut u32, wait: i32) -> i32;
    pub fn CancelIo(h: HANDLE) -> i32;
    pub fn Sleep(ms: u32);
    pub fn GetTickCount64() -> u64;
    pub fn GetEnvironmentVariableW(name: *const u16, buf: *mut u16, n: u32) -> u32;
    pub fn CreateDirectoryW(path: *const u16, sec: *mut c_void) -> i32;
    pub fn GetFileAttributesW(path: *const u16) -> u32;
    pub fn MultiByteToWideChar(cp: u32, flags: u32, s: *const u8, n: i32, out: *mut u16, on: i32) -> i32;
    pub fn WideCharToMultiByte(cp: u32, flags: u32, s: *const u16, n: i32, out: *mut u8, on: i32, d: *const u8, u: *mut i32) -> i32;
    pub fn GetModuleFileNameW(m: HINSTANCE, buf: *mut u16, n: u32) -> u32;
    pub fn CreateMutexW(sec: *mut c_void, own: i32, name: *const u16) -> HANDLE;
    pub fn GetCurrentProcessId() -> u32;
}
pub const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;
pub const GENERIC_READ: u32 = 0x80000000;
pub const GENERIC_WRITE: u32 = 0x40000000;
pub const FILE_SHARE_READ: u32 = 1;
pub const FILE_SHARE_WRITE: u32 = 2;
pub const OPEN_EXISTING: u32 = 3;
pub const CREATE_ALWAYS: u32 = 2;
pub const FILE_FLAG_OVERLAPPED: u32 = 0x40000000;
pub const CP_UTF8: u32 = 65001;
pub const CP_ACP: u32 = 0;

#[link(name = "hid")]
extern "system" {
    pub fn HidD_GetHidGuid(g: *mut GUID) -> ();
    pub fn HidD_GetAttributes(h: HANDLE, a: *mut HIDD_ATTRIBUTES) -> i32;
    pub fn HidD_GetPreparsedData(h: HANDLE, p: *mut *mut c_void) -> i32;
    pub fn HidD_FreePreparsedData(p: *mut c_void) -> i32;
    pub fn HidP_GetCaps(p: *mut c_void, c: *mut HIDP_CAPS) -> i32;
    pub fn HidD_SetFeature(h: HANDLE, buf: *mut c_void, len: u32) -> i32;
    pub fn HidD_GetFeature(h: HANDLE, buf: *mut c_void, len: u32) -> i32;
    pub fn HidD_GetManufacturerString(h: HANDLE, buf: *mut c_void, len: u32) -> i32;
    pub fn HidD_GetProductString(h: HANDLE, buf: *mut c_void, len: u32) -> i32;
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GUID { pub d1: u32, pub d2: u16, pub d3: u16, pub d4: [u8; 8] }
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct HIDD_ATTRIBUTES { pub Size: u32, pub VendorID: u16, pub ProductID: u16, pub VersionNumber: u16 }
#[repr(C)]
#[derive(Default)]
pub struct HIDP_CAPS {
    pub Usage: u16, pub UsagePage: u16, pub InputReportByteLength: u16, pub OutputReportByteLength: u16,
    pub FeatureReportByteLength: u16, pub Reserved: [u16; 17], pub NumberLinkCollectionNodes: u32,
    pub NumberInputButtonCaps: u32, pub NumberInputValueCaps: u32, pub NumberInputDataIndices: u32,
    pub NumberOutputButtonCaps: u32, pub NumberOutputValueCaps: u32, pub NumberOutputDataIndices: u32,
    pub NumberFeatureButtonCaps: u32, pub NumberFeatureValueCaps: u32, pub NumberFeatureDataIndices: u32,
}

#[link(name = "setupapi")]
extern "system" {
    pub fn SetupDiGetClassDevsW(g: *const GUID, e: *const u16, p: HWND, f: u32) -> HANDLE;
    pub fn SetupDiEnumDeviceInterfaces(s: HANDLE, info: *mut c_void, g: *const GUID, idx: u32, d: *mut SP_DEVICE_INTERFACE_DATA) -> i32;
    pub fn SetupDiGetDeviceInterfaceDetailW(s: HANDLE, d: *mut SP_DEVICE_INTERFACE_DATA, detail: *mut c_void, size: u32, needed: *mut u32, info: *mut c_void) -> i32;
    pub fn SetupDiDestroyDeviceInfoList(s: HANDLE) -> i32;
}
#[repr(C)]
pub struct SP_DEVICE_INTERFACE_DATA {
    pub cbSize: u32, pub InterfaceClassGuid: GUID, pub Flags: u32, pub Reserved: usize,
}
pub const DIGCF_PRESENT: u32 = 0x02;
pub const DIGCF_DEVICEINTERFACE: u32 = 0x10;

// ---- helpers ----
/// Encodes a Rust string as a NUL-terminated UTF-16 buffer for `*W` APIs.
pub fn wide(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

/// `OVERLAPPED` as laid out on 64-bit Windows.
#[repr(C)]
pub struct OVERLAPPED {
    pub internal: usize,
    pub internal_high: usize,
    pub offset: u32,
    pub offset_high: u32,
    pub event: HANDLE,
}

impl OVERLAPPED {
    pub fn new(event: HANDLE) -> OVERLAPPED {
        OVERLAPPED { internal: 0, internal_high: 0, offset: 0, offset_high: 0, event }
    }
}

pub const HALFTONE: i32 = 4;
pub const AC_SRC_ALPHA: u8 = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BLENDFUNCTION { pub BlendOp: u8, pub BlendFlags: u8, pub SourceConstantAlpha: u8, pub AlphaFormat: u8 }
#[link(name = "gdi32")]
extern "system" {
    pub fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetBrushOrgEx(hdc: HDC, x: i32, y: i32, old: *mut POINT) -> i32;
}
#[link(name = "msimg32")]
extern "system" {
    pub fn AlphaBlend(d: HDC, x: i32, y: i32, w: i32, h: i32, s: HDC, sx: i32, sy: i32, sw: i32, sh: i32, f: BLENDFUNCTION) -> i32;
}
