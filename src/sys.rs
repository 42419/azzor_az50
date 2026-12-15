//! Minimal Win32 FFI layer (no external crates).
//!
//! Only the APIs the application actually calls live here: window sizing
//! (`user32`), file and environment access (`kernel32`) and HID enumeration
//! (`hid` / `setupapi`). Type and constant names follow the Windows SDK
//! spelling (`HWND`, `HANDLE`, …).

#![cfg_attr(not(windows), allow(dead_code))]

#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]

use core::ffi::c_void;

pub type HWND = *mut c_void;
pub type HANDLE = *mut c_void;

// ---- user32 ---------------------------------------------------------------

#[cfg_attr(windows, link(name = "user32"))]
extern "system" {
    pub fn FindWindowW(cls: *const u16, title: *const u16) -> HWND;
    pub fn SetWindowPos(h: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
}

// ---- kernel32 -------------------------------------------------------------

#[cfg_attr(windows, link(name = "kernel32"))]
extern "system" {
    pub fn CreateFileW(
        path: *const u16,
        access: u32,
        share: u32,
        sec: *mut c_void,
        disp: u32,
        flags: u32,
        tmpl: HANDLE,
    ) -> HANDLE;
    pub fn ReadFile(h: HANDLE, buf: *mut c_void, n: u32, read: *mut u32, ov: *mut c_void) -> i32;
    pub fn WriteFile(h: HANDLE, buf: *const c_void, n: u32, written: *mut u32, ov: *mut c_void) -> i32;
    pub fn CloseHandle(h: HANDLE) -> i32;
    pub fn GetLastError() -> u32;
    pub fn CreateEventW(a: *mut c_void, manual: i32, init: i32, name: *const u16) -> HANDLE;
    pub fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
    pub fn ResetEvent(h: HANDLE) -> i32;
    pub fn GetOverlappedResult(h: HANDLE, ov: *mut c_void, n: *mut u32, wait: i32) -> i32;
    pub fn CancelIo(h: HANDLE) -> i32;
    pub fn Sleep(ms: u32);
    pub fn GetEnvironmentVariableW(name: *const u16, buf: *mut u16, n: u32) -> u32;
    pub fn CreateDirectoryW(path: *const u16, sec: *mut c_void) -> i32;
    pub fn GetFileAttributesW(path: *const u16) -> u32;
}

pub const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;
pub const GENERIC_READ: u32 = 0x8000_0000;
pub const GENERIC_WRITE: u32 = 0x4000_0000;
pub const FILE_SHARE_READ: u32 = 1;
pub const FILE_SHARE_WRITE: u32 = 2;
pub const OPEN_EXISTING: u32 = 3;
pub const CREATE_ALWAYS: u32 = 2;
pub const FILE_FLAG_OVERLAPPED: u32 = 0x4000_0000;

// ---- hid.dll --------------------------------------------------------------

#[cfg_attr(windows, link(name = "hid"))]
extern "system" {
    pub fn HidD_GetHidGuid(g: *mut GUID);
    pub fn HidD_GetAttributes(h: HANDLE, a: *mut HIDD_ATTRIBUTES) -> i32;
    pub fn HidD_GetPreparsedData(h: HANDLE, p: *mut *mut c_void) -> i32;
    pub fn HidD_FreePreparsedData(p: *mut c_void) -> i32;
    pub fn HidP_GetCaps(p: *mut c_void, c: *mut HIDP_CAPS) -> i32;
    pub fn HidD_SetFeature(h: HANDLE, buf: *mut c_void, len: u32) -> i32;
    pub fn HidD_GetFeature(h: HANDLE, buf: *mut c_void, len: u32) -> i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GUID {
    pub d1: u32,
    pub d2: u16,
    pub d3: u16,
    pub d4: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct HIDD_ATTRIBUTES {
    pub Size: u32,
    pub VendorID: u16,
    pub ProductID: u16,
    pub VersionNumber: u16,
}

#[repr(C)]
#[derive(Default)]
pub struct HIDP_CAPS {
    pub Usage: u16,
    pub UsagePage: u16,
    pub InputReportByteLength: u16,
    pub OutputReportByteLength: u16,
    pub FeatureReportByteLength: u16,
    pub Reserved: [u16; 17],
    pub NumberLinkCollectionNodes: u32,
    pub NumberInputButtonCaps: u32,
    pub NumberInputValueCaps: u32,
    pub NumberInputDataIndices: u32,
    pub NumberOutputButtonCaps: u32,
    pub NumberOutputValueCaps: u32,
    pub NumberOutputDataIndices: u32,
    pub NumberFeatureButtonCaps: u32,
    pub NumberFeatureValueCaps: u32,
    pub NumberFeatureDataIndices: u32,
}

// ---- setupapi.dll ---------------------------------------------------------

#[cfg_attr(windows, link(name = "setupapi"))]
extern "system" {
    pub fn SetupDiGetClassDevsW(g: *const GUID, e: *const u16, p: HWND, f: u32) -> HANDLE;
    pub fn SetupDiEnumDeviceInterfaces(
        s: HANDLE,
        info: *mut c_void,
        g: *const GUID,
        idx: u32,
        d: *mut SP_DEVICE_INTERFACE_DATA,
    ) -> i32;
    pub fn SetupDiGetDeviceInterfaceDetailW(
        s: HANDLE,
        d: *mut SP_DEVICE_INTERFACE_DATA,
        detail: *mut c_void,
        size: u32,
        needed: *mut u32,
        info: *mut c_void,
    ) -> i32;
    pub fn SetupDiDestroyDeviceInfoList(s: HANDLE) -> i32;
}

#[repr(C)]
pub struct SP_DEVICE_INTERFACE_DATA {
    pub cbSize: u32,
    pub InterfaceClassGuid: GUID,
    pub Flags: u32,
    pub Reserved: usize,
}

pub const DIGCF_PRESENT: u32 = 0x02;
pub const DIGCF_DEVICEINTERFACE: u32 = 0x10;

// ---- helpers --------------------------------------------------------------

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