//! Shared device status model and `0x30` reply parser.
//!
//! The same packet layout is produced by both the Windows HID backend and the
//! Linux preview stub, and parsed by the self-test without hardware attached.

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Transport {
    Feature,
    Interrupt,
}

/// Device status parsed from the identify / status reply (`0x30`).
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Info {
    pub identify: [u8; 4],
    pub fw: u16,
    pub power: u8,
    /// Raw status byte from the identify reply (p[12] of the payload).
    pub charging: u8,
    /// True while the mouse reports itself online (payload byte 14).
    pub online: bool,
    /// Raw sensor code (byte 8); `0x11` maps to PixArt 0x3311, `0x25` to 0x3325.
    pub sensor_code: u8,
    /// Sensor model id (0x3311 / 0x3325 / 0x3335 / 0x3395), 0 if unknown.
    pub sensor: u16,
    /// Current hardware DPI stage (0-based), when reported.
    pub active_stage: Option<u8>,
    /// Number of enabled DPI stages stored on the mouse (byte 9 low nibble).
    pub stage_count: Option<u8>,
}

/// Maps the sensor code in the `0x30` reply to the model ids listed in
/// `device/mouse/MS.ini` (jump table at `0x417194` in the stock binary).
pub fn sensor_model(code: u8) -> u16 {
    match code {
        0x11 => 0x3311,
        0x25 => 0x3325,
        0x35 => 0x3335,
        0x95 => 0x3395,
        _ => 0,
    }
}

/// Decodes the 0x30 identify / status reply.
///
/// Layout verified against `CDevSprime::GetDeviceInfo` / `GetPower` /
/// `GetOnline`: `[0..4]` identify, `[4..6]` firmware (little endian),
/// `[8]` sensor code, `[9] >> 4` active stage (1-based on the wire),
/// `[11]` battery percent, `[12]` status byte, `[14]` online flag.
pub fn parse_info(p: &[u8]) -> Option<Info> {
    if p.len() < 15 {
        return None;
    }
    let mut identify = [0u8; 4];
    identify.copy_from_slice(&p[0..4]);
    let stage_hi = p[9] >> 4;
    let stage_lo = p[9] & 0x0F;
    let sensor_code = p[8];
    Some(Info {
        identify,
        fw: (p[5] as u16) << 8 | p[4] as u16,
        power: p[11],
        charging: p[12],
        online: p[14] != 0,
        sensor_code,
        sensor: sensor_model(sensor_code),
        active_stage: if stage_hi == 0 {
            None
        } else {
            Some(stage_hi - 1)
        },
        // Low nibble mirrors the enabled stage count (same packing convention
        // as the sibling 0x30/0x13 status replies). 0 or out-of-range values
        // are treated as "not reported" and leave the local count untouched.
        stage_count: if (1..=8).contains(&stage_lo) {
            Some(stage_lo)
        } else {
            None
        },
    })
}
