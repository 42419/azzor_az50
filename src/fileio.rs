//! Small Win32 file helpers (UTF-8 text files under %APPDATA%).

use crate::sys::*;
use core::ffi::c_void;

const MAX_PATH_CHARS: usize = 512;

/// Returns `%APPDATA%\<app>` (falls back to `.\<app>` if the variable is unset).
pub fn app_data_dir(app: &str) -> String {
    unsafe {
        let mut buf = [0u16; MAX_PATH_CHARS];
        let n = GetEnvironmentVariableW(wide("APPDATA").as_ptr(), buf.as_mut_ptr(), MAX_PATH_CHARS as u32);
        let base = if n == 0 || n as usize >= MAX_PATH_CHARS {
            ".".to_string()
        } else {
            String::from_utf16_lossy(&buf[..n as usize])
        };
        format!("{}\\{}", base, app)
    }
}

/// Creates `path` if it does not exist yet.
pub fn ensure_dir(path: &str) {
    unsafe {
        if GetFileAttributesW(wide(path).as_ptr()) == 0xFFFF_FFFF {
            CreateDirectoryW(wide(path).as_ptr(), core::ptr::null_mut());
        }
    }
}

/// Overwrites `path` with UTF-8 `data`.
pub fn write_text(path: &str, data: &str) -> bool {
    unsafe {
        let h = CreateFileW(
            wide(path).as_ptr(),
            GENERIC_WRITE,
            0,
            core::ptr::null_mut(),
            CREATE_ALWAYS,
            0,
            core::ptr::null_mut(),
        );
        if h == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut written = 0u32;
        let bytes = data.as_bytes();
        let ok = WriteFile(
            h,
            bytes.as_ptr() as *const c_void,
            bytes.len() as u32,
            &mut written,
            core::ptr::null_mut(),
        ) != 0;
        CloseHandle(h);
        ok
    }
}

/// Reads a whole UTF-8 text file, or `None` when it cannot be opened.
pub fn read_text(path: &str) -> Option<String> {
    unsafe {
        let h = CreateFileW(
            wide(path).as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ,
            core::ptr::null_mut(),
            OPEN_EXISTING,
            0,
            core::ptr::null_mut(),
        );
        if h == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut out = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let mut got = 0u32;
            if ReadFile(h, buf.as_mut_ptr() as *mut c_void, buf.len() as u32, &mut got, core::ptr::null_mut()) == 0 {
                break;
            }
            if got == 0 {
                break;
            }
            out.extend_from_slice(&buf[..got as usize]);
        }
        CloseHandle(h);
        Some(String::from_utf8_lossy(&out).into_owned())
    }
}