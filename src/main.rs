//! AZZOR AZ50 configuration utility — entry point.
//!
//! Running the executable with `AZZOR_SELFTEST=1` performs the headless
//! self-test instead of opening the window (see [`selftest`]).

#![windows_subsystem = "windows"]

mod asset;
mod device;
mod fileio;
#[cfg(windows)]
mod hid;
#[cfg(not(windows))]
#[path = "hid_linux.rs"]
mod hid;
mod ini;
mod macro_codec;
mod model;
mod png;
mod selftest;
mod service;
mod status;
mod sys;
mod ui;
mod util;

fn main() {
    if std::env::var("AZZOR_SELFTEST").is_ok() {
        std::process::exit(selftest::run());
    }

    let cfg = tessera_ui::renderer::TesseraConfig {
        window_title: "AZZOR AZ50".to_string(),
        window: tessera_ui::renderer::WindowConfig {
            transparent: false,
            resizable: true,
            ..Default::default()
        },
        ..Default::default()
    };

    #[cfg(windows)]
    resize_on_start();

    let result = tessera_ui::EntryPoint::new(ui::app)
        .package(tessera_components::ComponentsPackage)
        .config(cfg)
        .run_desktop();
    if let Err(e) = result {
        let _ = std::fs::write("azzor-startup-error.txt", format!("{e}"));
    }
}

/// Tessera opens a default-sized window; resize it once it appears so the
/// dashboard has room for the sidebar and two-column pages.
#[cfg(windows)]
fn resize_on_start() {
    use crate::sys::*;
    std::thread::spawn(|| {
        let title = wide("AZZOR AZ50");
        for _ in 0..160 {
            unsafe {
                let h = FindWindowW(core::ptr::null(), title.as_ptr());
                if !h.is_null() {
                    // SWP_NOMOVE | SWP_NOZORDER keeps the OS-chosen position.
                    SetWindowPos(h, core::ptr::null_mut(), 0, 0, 1180, 800, 0x0002 | 0x0004);
                    // winit may still apply its default 800x600 size right after
                    // the window is first mapped, so re-apply once it settles.
                    std::thread::sleep(std::time::Duration::from_millis(350));
                    SetWindowPos(h, core::ptr::null_mut(), 0, 0, 1180, 800, 0x0002 | 0x0004);
                    break;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    });
}
