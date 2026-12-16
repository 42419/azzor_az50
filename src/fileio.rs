//! Small Win32 file helpers (UTF-8 text files under %APPDATA%).

#[cfg(windows)]
use crate::sys::*;
#[cfg(windows)]
use core::ffi::c_void;

#[cfg(windows)]
const MAX_PATH_CHARS: usize = 512;

#[cfg(windows)]
/// Returns `%APPDATA%\<app>` (falls back to `.\<app>` if the variable is unset).
pub fn app_data_dir(app: &str) -> String {
    unsafe {
        let mut buf = [0u16; MAX_PATH_CHARS];
        let n = GetEnvironmentVariableW(
            wide("APPDATA").as_ptr(),
            buf.as_mut_ptr(),
            MAX_PATH_CHARS as u32,
        );
        let base = if n == 0 || n as usize >= MAX_PATH_CHARS {
            ".".to_string()
        } else {
            String::from_utf16_lossy(&buf[..n as usize])
        };
        format!("{}\\{}", base, app)
    }
}

#[cfg(windows)]
/// Creates `path` if it does not exist yet.
pub fn ensure_dir(path: &str) {
    unsafe {
        if GetFileAttributesW(wide(path).as_ptr()) == 0xFFFF_FFFF {
            CreateDirectoryW(wide(path).as_ptr(), core::ptr::null_mut());
        }
    }
}

#[cfg(windows)]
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

#[cfg(windows)]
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
            if ReadFile(
                h,
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as u32,
                &mut got,
                core::ptr::null_mut(),
            ) == 0
            {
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
// ---------------------------------------------------------------------------
// Non-Windows fallback: lets the headless preview / self-test build run on a
// Linux workstation. The shipping target is always Windows.
// ---------------------------------------------------------------------------

#[cfg(not(windows))]
pub mod fallback {
    pub fn app_data_dir(app: &str) -> String {
        let base = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        format!("{}/.local/share/{}", base, app)
    }

    pub fn ensure_dir(path: &str) {
        let _ = std::fs::create_dir_all(path);
    }

    pub fn write_text(path: &str, data: &str) -> bool {
        std::fs::write(path, data).is_ok()
    }

    pub fn read_text(path: &str) -> Option<String> {
        std::fs::read_to_string(path).ok()
    }
}

#[cfg(not(windows))]
pub use fallback::{app_data_dir, ensure_dir, read_text, write_text};
