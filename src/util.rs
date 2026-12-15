//! Shared colour and small numeric helpers.
//!
//! Colours are stored as 0x00RRGGBB `COLORREF` values (the byte order GDI
//! expects), so these helpers are shared by the theme, the drawing layer and
//! the widgets.

/// Packs RGB components into a GDI `COLORREF`.
pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

/// Linearly interpolates `a` towards `b`; `t` is clamped to `0..=1`.
pub fn blend(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |shift: u32| -> u8 {
        let av = ((a >> shift) & 0xFF) as f32;
        let bv = ((b >> shift) & 0xFF) as f32;
        (av + (bv - av) * t) as u8
    };
    rgb(lerp(0), lerp(8), lerp(16))
}

/// Formats a colour as an upper-case `#RRGGBB` string.
pub fn hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

/// Channel labels shared by every RGB slider group.
pub const CHANNEL_LABELS: [&str; 3] = ["R", "G", "B"];

/// Tints used for the red / green / blue sliders.
pub const CHANNEL_TINTS: [u32; 3] = [rgb(232, 84, 92), rgb(72, 199, 116), rgb(84, 140, 240)];