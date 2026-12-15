//! Small shared formatting helpers for colours.

/// Formats a colour as an upper-case `#RRGGBB` string.
pub fn hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

/// Channel labels shared by every RGB slider group.
pub const CHANNEL_LABELS: [&str; 3] = ["R", "G", "B"];
