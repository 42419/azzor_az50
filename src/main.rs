//! AZZOR AZ50 configuration utility — entry point.
//!
//! Running the executable with `AZZOR_SELFTEST=1` performs the headless
//! self-test instead of opening the window (see [`selftest`]).

#![windows_subsystem = "windows"]

mod asset;
mod bitmap;
mod device;
mod draw;
mod fileio;
mod hid;
mod ini;
mod model;
mod png;
mod selftest;
mod sys;
mod theme;
mod ui;
mod util;
mod window;

fn main() {
    if std::env::var("AZZOR_SELFTEST").is_ok() {
        std::process::exit(selftest::run());
    }
    window::run();
}
