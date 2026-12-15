//! Material 3 Expressive theme setup and colour helpers.

use tessera_components::md3::theme::MaterialTheme;
use tessera_ui::Color;

/// Seed colour for the dark M3 Expressive scheme (azure / indigo).
pub const SEED: (u8, u8, u8) = (108, 140, 255);

pub fn dark_theme() -> MaterialTheme {
    MaterialTheme::from_seed(Color::from_rgb_u8(SEED.0, SEED.1, SEED.2), true)
}

pub fn rgb(c: [u8; 3]) -> Color {
    Color::from_rgb_u8(c[0], c[1], c[2])
}
