//! Hardware macro wire codec, transcribed from the stock
//! `CDevSprime::StMacro_To_HdMacro` (RVA 0x5B0C0).
//!
//! Each keyboard/mouse/media action becomes three bytes:
//! `[category<<4 | delay_hi, delay_lo, code]`, with bit 7 of the first byte
//! set on key-up. Delay is a 12-bit millisecond value attached to the action
//! itself; standalone delay rows are folded into the preceding action.

use crate::model::{ActKind, Action, Macro};

/// Keyboard VK → HID usage pairs, transcribed from RVA 0x1C0780 (112 entries).
const VK_TO_HID: &[(u8, u8)] = &[
    (0x64, 0xE2),
    (0x29, 0x1B),
    (0x3A, 0x70),
    (0x3B, 0x71),
    (0x3C, 0x72),
    (0x3D, 0x73),
    (0x3E, 0x74),
    (0x3F, 0x75),
    (0x40, 0x76),
    (0x41, 0x77),
    (0x42, 0x78),
    (0x43, 0x79),
    (0x44, 0x7A),
    (0x45, 0x7B),
    (0x04, 0x41),
    (0x05, 0x42),
    (0x06, 0x43),
    (0x07, 0x44),
    (0x08, 0x45),
    (0x09, 0x46),
    (0x0A, 0x47),
    (0x0B, 0x48),
    (0x0C, 0x49),
    (0x0D, 0x4A),
    (0x0E, 0x4B),
    (0x0F, 0x4C),
    (0x10, 0x4D),
    (0x11, 0x4E),
    (0x12, 0x4F),
    (0x13, 0x50),
    (0x14, 0x51),
    (0x15, 0x52),
    (0x16, 0x53),
    (0x17, 0x54),
    (0x18, 0x55),
    (0x19, 0x56),
    (0x1A, 0x57),
    (0x1B, 0x58),
    (0x1C, 0x59),
    (0x1D, 0x5A),
    (0x1E, 0x31),
    (0x1F, 0x32),
    (0x20, 0x33),
    (0x21, 0x34),
    (0x22, 0x35),
    (0x23, 0x36),
    (0x24, 0x37),
    (0x25, 0x38),
    (0x26, 0x39),
    (0x27, 0x30),
    (0x2B, 0x09),
    (0x39, 0x14),
    (0x28, 0x0D),
    (0x2A, 0x08),
    (0x2C, 0x20),
    (0x2F, 0xDB),
    (0x30, 0xDD),
    (0x31, 0xDC),
    (0x33, 0xBA),
    (0x34, 0xDE),
    (0x36, 0xBC),
    (0x37, 0xBE),
    (0x38, 0xBF),
    (0x35, 0xC0),
    (0x2E, 0xBB),
    (0x2D, 0xBD),
    (0x46, 0x2C),
    (0x47, 0x91),
    (0x48, 0x13),
    (0x49, 0x2D),
    (0x4A, 0x24),
    (0x4B, 0x21),
    (0x4C, 0x2E),
    (0x4D, 0x23),
    (0x4E, 0x22),
    (0x52, 0x26),
    (0x51, 0x28),
    (0x50, 0x25),
    (0x4F, 0x27),
    (0x59, 0x61),
    (0x5A, 0x62),
    (0x5B, 0x63),
    (0x5C, 0x64),
    (0x5D, 0x65),
    (0x5E, 0x66),
    (0x5F, 0x67),
    (0x60, 0x68),
    (0x61, 0x69),
    (0x62, 0x60),
    (0x57, 0x6B),
    (0x56, 0x6D),
    (0x55, 0x6A),
    (0x54, 0x6F),
    (0x53, 0x90),
    (0x58, 0xFD),
    (0x63, 0x6E),
    (0xE0, 0xA2),
    (0xE1, 0xA0),
    (0xE2, 0xA4),
    (0xE3, 0x5B),
    (0xE4, 0xA3),
    (0xE5, 0xA1),
    (0xE6, 0xA5),
    (0xE7, 0x5C),
    (0x65, 0x5D),
    (0x85, 0xC2),
    (0x87, 0xC1),
    (0x89, 0xC3),
    (0x32, 0xD8),
    (0x8A, 0xDA),
    (0x88, 0xD7),
    (0x8B, 0xEB),
];

/// Special VK/internal codes intercepted before the keyboard table. Returns
/// `(category, code_byte)`: category 2 = mouse buttons, 1 = media keys.
fn special(code: u16) -> Option<(u8, u8)> {
    Some(match code {
        0x10 | 0xA0 => (2, 0x02),
        0x11 | 0xA2 => (2, 0x01),
        0x12 | 0xA4 => (2, 0x04),
        0x5B => (2, 0x08),
        0x5C => (2, 0x80),
        0xA1 => (2, 0x20),
        0xA3 => (2, 0x10),
        0xA5 => (2, 0x40),
        0xF0 => (1, 0x01),
        0xF1 => (1, 0x02),
        0xF2 => (1, 0x04),
        0xF3 => (1, 0x08),
        0xF4 => (1, 0x10),
        _ => return None,
    })
}

fn hid_usage(vk: u16) -> Option<u8> {
    if vk > 0xFF {
        return None;
    }
    VK_TO_HID
        .iter()
        .find(|&&(_, pair_vk)| pair_vk as u16 == vk)
        .map(|&(hid, _)| hid)
}

/// Encodes one press/release action, or `None` when the original driver would
/// drop it (unknown VK or zero code).
pub fn encode_action(code: u16, pressed: bool, delay_ms: u32) -> Option<[u8; 3]> {
    if code == 0 {
        return None;
    }
    let (category, code_byte) = match special(code) {
        Some(v) => v,
        None => {
            let hid = hid_usage(code)?;
            (3, hid)
        }
    };
    let delay = delay_ms.min(0xFFF) as u16;
    let mut b0 = (category << 4) | ((delay >> 8) & 0x0F) as u8;
    if !pressed {
        b0 |= 0x80;
    }
    Some([b0, (delay & 0xFF) as u8, code_byte])
}

/// Flattens the UI action list the way the stock UI does before encoding:
/// delay rows are absorbed into the previous action's delay field.
fn flatten(actions: &[Action]) -> Vec<(u16, bool, u32)> {
    let mut out: Vec<(u16, bool, u32)> = Vec::new();
    let mut pending: u32 = 0;
    for a in actions {
        if a.kind == ActKind::Delay {
            let d = a.delay as u32;
            match out.last_mut() {
                Some(last) => last.2 = last.2.saturating_add(d),
                None => pending = pending.saturating_add(d),
            }
            continue;
        }
        let pressed = matches!(a.kind, ActKind::KeyDown | ActKind::MouseDown);
        out.push((a.code, pressed, a.delay as u32 + pending));
        pending = 0;
    }
    out
}

/// Encodes a macro into the compact 3-byte-per-action wire form. Standalone
/// delay rows and unknown keys are skipped exactly like the stock encoder.
pub fn encode_macro(m: &Macro) -> Vec<u8> {
    let mut out = Vec::with_capacity(m.actions.len() * 3);
    for (code, pressed, delay) in flatten(&m.actions) {
        if let Some(triple) = encode_action(code, pressed, delay) {
            out.extend_from_slice(&triple);
        }
    }
    out
}
