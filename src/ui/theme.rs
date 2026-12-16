//! Material 3 Expressive theme setup, colour presets and system theme tracking.

use std::time::Duration;

use tessera_components::image::ImageData;
use tessera_components::md3::theme::MaterialTheme;
use tessera_ui::{Color, State};

use super::state::UiState;
use crate::fileio;
use crate::ini::Ini;

const APP_NAME: &str = "AZZOR";
const PREFS_FILE: &str = "appearance.ini";

/// How the interface chooses between the light and dark colour schemes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemeMode {
    /// Follow the operating system's app theme.
    #[default]
    System,
    /// Always use the light scheme.
    Light,
    /// Always use the dark scheme.
    Dark,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 3] = [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark];

    pub const fn label(self) -> &'static str {
        match self {
            ThemeMode::System => "跟随系统",
            ThemeMode::Light => "浅色",
            ThemeMode::Dark => "深色",
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }

    pub fn from_key(value: &str) -> ThemeMode {
        match value.trim().to_ascii_lowercase().as_str() {
            "light" => ThemeMode::Light,
            "dark" => ThemeMode::Dark,
            _ => ThemeMode::System,
        }
    }

    /// Resolves the effective dark-mode flag for a detected system theme.
    pub const fn resolve(self, system_dark: bool) -> bool {
        match self {
            ThemeMode::System => system_dark,
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        }
    }
}

/// A named seed colour offered as an interface palette preset.
#[derive(Clone, Copy, Debug)]
pub struct PalettePreset {
    pub name: &'static str,
    pub seed: (u8, u8, u8),
}

/// Interface colour presets. The first entry is the original azure scheme.
pub const PALETTES: [PalettePreset; 6] = [
    PalettePreset {
        name: "蔚蓝",
        seed: (108, 140, 255),
    },
    PalettePreset {
        name: "青翠",
        seed: (40, 168, 136),
    },
    PalettePreset {
        name: "紫罗兰",
        seed: (158, 112, 255),
    },
    PalettePreset {
        name: "玫瑰",
        seed: (236, 94, 144),
    },
    PalettePreset {
        name: "琥珀",
        seed: (238, 158, 48),
    },
    PalettePreset {
        name: "石墨",
        seed: (128, 140, 164),
    },
];

pub const DEFAULT_PALETTE: usize = 0;

/// User interface preferences persisted separately from device settings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UiPrefs {
    pub mode: ThemeMode,
    pub palette: u8,
}

impl Default for UiPrefs {
    fn default() -> UiPrefs {
        UiPrefs {
            mode: ThemeMode::System,
            palette: DEFAULT_PALETTE as u8,
        }
    }
}

impl UiPrefs {
    pub fn palette_index(self) -> usize {
        (self.palette as usize).min(PALETTES.len() - 1)
    }

    pub fn palette(self) -> PalettePreset {
        PALETTES[self.palette_index()]
    }

    pub fn is_dark(self, system_dark: bool) -> bool {
        self.mode.resolve(system_dark)
    }
}

fn prefs_path() -> String {
    let dir = fileio::app_data_dir(APP_NAME);
    #[cfg(windows)]
    {
        format!("{}\\{}", dir, PREFS_FILE)
    }
    #[cfg(not(windows))]
    {
        format!("{}/{}", dir, PREFS_FILE)
    }
}

/// Loads persisted appearance preferences (falls back to system + azure).
pub fn load_prefs() -> UiPrefs {
    let mut prefs = UiPrefs::default();
    let Some(text) = fileio::read_text(&prefs_path()) else {
        return prefs;
    };
    let ini = Ini::parse(&text);
    if let Some(mode) = ini.get("ui", "theme") {
        prefs.mode = ThemeMode::from_key(mode);
    }
    let last = (PALETTES.len() - 1) as i64;
    prefs.palette = ini
        .num("ui", "palette", DEFAULT_PALETTE as i64)
        .clamp(0, last) as u8;
    prefs
}

/// Persists appearance preferences to `%APPDATA%\AZZOR\appearance.ini`.
pub fn save_prefs(prefs: &UiPrefs) {
    fileio::ensure_dir(&fileio::app_data_dir(APP_NAME));
    let mut ini = Ini::new();
    ini.set("ui", "theme", prefs.mode.key());
    ini.set("ui", "palette", prefs.palette_index().to_string());
    fileio::write_text(&prefs_path(), &ini.render());
}

/// Builds the Material 3 Expressive theme for the given preferences.
pub fn build_theme(prefs: UiPrefs, system_dark: bool) -> MaterialTheme {
    let seed = prefs.palette().seed;
    MaterialTheme::from_seed(
        Color::from_rgb_u8(seed.0, seed.1, seed.2),
        prefs.is_dark(system_dark),
    )
}

/// Detects whether the operating system currently prefers a dark app theme.
///
/// `AZZOR_THEME=light|dark` overrides detection (useful for headless previews).
/// Returns `None` when the platform cannot be queried.
pub fn system_prefers_dark() -> Option<bool> {
    if let Ok(v) = std::env::var("AZZOR_THEME") {
        match v.trim().to_ascii_lowercase().as_str() {
            "dark" => return Some(true),
            "light" => return Some(false),
            _ => {}
        }
    }
    platform_prefers_dark()
}

#[cfg(windows)]
fn platform_prefers_dark() -> Option<bool> {
    crate::sys::apps_use_light_theme().map(|light| !light)
}

#[cfg(not(windows))]
fn platform_prefers_dark() -> Option<bool> {
    let out = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
    if text.contains("prefer-dark") {
        Some(true)
    } else if text.contains("prefer-light") || text.contains("default") {
        Some(false)
    } else {
        None
    }
}

/// Starts the system theme watcher once for the lifetime of the window.
///
/// The polling loop runs as a Tessera UI task: `tokio::time::sleep` wakes the
/// task onto the UI dispatcher, so the `State` write happens on the UI thread
/// immediately before a rebuild. Mutating `State` from a plain `std::thread`
/// can stall on the session gate while the event loop is idle and leave the
/// window unrepainted until the next input event.
pub fn start_theme_watcher(st: State<UiState>) -> tessera_ui::Task {
    tessera_ui::spawn(tessera_ui::Dispatcher::Ui, async move {
        loop {
            if let Some(current) = system_prefers_dark() {
                let changed = st.with(|u| u.system_dark != current);
                if changed {
                    st.with_mut(|u| u.system_dark = current);
                }
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    })
}

/// Converts an sRGB triple into a Tessera colour.
pub fn rgb(c: [u8; 3]) -> Color {
    Color::from_rgb_u8(c[0], c[1], c[2])
}

/// Picks a readable foreground colour for a coloured container (WCAG luminance threshold).
pub fn contrast_on(c: [u8; 3]) -> Color {
    let linear = |v: u8| {
        let s = v as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let l = 0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2]);
    if l > 0.179 {
        Color::from_rgb_u8(24, 24, 30)
    } else {
        Color::from_rgb_u8(248, 249, 252)
    }
}

/// Renders an anti-aliased 64px circular colour swatch for palette chips.
pub fn swatch_image(seed: (u8, u8, u8)) -> ImageData {
    const SIZE: u32 = 64;
    const CENTER: f32 = 31.5;
    const RADIUS: f32 = 27.0;
    let mut px = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 - CENTER;
            let dy = y as f32 - CENTER;
            let dist = (dx * dx + dy * dy).sqrt();
            let alpha = (RADIUS + 0.75 - dist).clamp(0.0, 1.0);
            px.extend_from_slice(&[seed.0, seed.1, seed.2, (alpha * 255.0).round() as u8]);
        }
    }
    ImageData::from_rgba(px, SIZE, SIZE)
}
