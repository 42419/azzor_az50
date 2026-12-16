//! Headless self-test of the protocol encoders and settings persistence.
//!
//! Runs with `AZZOR_SELFTEST=1 AZZOR.exe`. Every expected byte sequence was
//! recovered from the original `CBMouse.exe` driver routines, so this doubles
//! as a regression test for the wire protocol. Exit code 0 means success.

use crate::device::Link;
use crate::hid::{DeviceRef, DETAIL_CBSIZE};
use crate::model::*;
use crate::status::{parse_info, sensor_model};
use crate::sys::HIDP_CAPS;
use crate::ui::theme::{load_prefs, save_prefs, ThemeMode, UiPrefs, PALETTES};

struct Report {
    pass: u32,
    fail: u32,
    log: String,
}

impl Report {
    fn new() -> Report {
        Report {
            pass: 0,
            fail: 0,
            log: String::new(),
        }
    }

    fn check(&mut self, name: &str, ok: bool, detail: &str) {
        if ok {
            self.pass += 1;
            self.log.push_str(&format!("PASS  {}\n", name));
        } else {
            self.fail += 1;
            self.log
                .push_str(&format!("FAIL  {}  ({})\n", name, detail));
        }
    }

    fn eq<T: PartialEq + core::fmt::Debug>(&mut self, name: &str, got: T, want: T) {
        let ok = got == want;
        let d = format!("got {:?}, want {:?}", got, want);
        self.check(name, ok, &d);
    }
}

pub fn run() -> i32 {
    let original = load();
    let mut r = Report::new();
    r.log
        .push_str("AZZOR AZ50 self-test\n====================\n");

    // ---- polling rate (0x07) ---------------------------------------------
    r.eq("rate 125", Link::rate_byte(125), Some(8u8));
    r.eq("rate 250", Link::rate_byte(250), Some(4u8));
    r.eq("rate 500", Link::rate_byte(500), Some(2u8));
    r.eq("rate 1000", Link::rate_byte(1000), Some(1u8));
    r.eq("rate 2000", Link::rate_byte(2000), Some(0x10u8));
    r.eq("rate 4000", Link::rate_byte(4000), Some(0x20u8));
    r.eq("invalid rate rejected", Link::rate_byte(777), None);

    // ---- debounce / LOD / sleep ------------------------------------------
    r.eq("debounce clamps low", Link::debounce_byte(1), 4u8);
    r.eq("debounce rounds to even", Link::debounce_byte(7), 6u8);
    r.eq("debounce keeps 20", Link::debounce_byte(20), 20u8);
    r.eq("debounce clamps high", Link::debounce_byte(99), 20u8);
    r.eq("lod byte (1mm)", Link::lod_payload(1), [2u8, 0u8]);
    r.eq("lod byte (2mm)", Link::lod_payload(2), [3u8, 0u8]);
    r.eq(
        "sleep payload flag off",
        Link::sleep_payload(10, false),
        [10u8, 0u8],
    );
    r.eq(
        "sleep payload flag on",
        Link::sleep_payload(5, true),
        [5u8, 1u8],
    );

    // ---- key function -> 24-bit hardware matrix code ---------------------
    let s = Settings::default();
    let hw = |id: u32| key_hw_value(id, &s.macros);
    r.eq("hw left", hw(FN_LEFT), Some(0x00120));
    r.eq("hw right", hw(FN_RIGHT), Some(0x00220));
    r.eq("hw middle", hw(FN_MIDDLE), Some(0x00420));
    r.eq("hw forward", hw(FN_FORWARD), Some(0x01020));
    r.eq("hw backward", hw(FN_BACKWARD), Some(0x00820));
    r.eq("hw wheel up", hw(FN_SCROLL_UP), Some(0x00130));
    r.eq("hw wheel down", hw(FN_SCROLL_DOWN), Some(0x0FF30));
    r.eq("hw dpi cycle", hw(FN_DPI_CYCLE), Some(0x00150));
    r.eq("hw dpi up", hw(FN_DPI_UP), Some(0x00370));
    r.eq("hw dpi down", hw(FN_DPI_DOWN), Some(0x00270));
    r.eq("hw disabled", hw(FN_DISABLE), Some(0x00070));
    r.eq("hw media play/pause", hw(0x0400_0022), Some(0x0CD90));
    r.eq("hw media brightness+", hw(0x0400_0029), Some(0x06F90));
    r.eq("hw media favorites", hw(0x0400_0039), Some(0x22A90));
    r.eq("hw adv close window", hw(0x0600_0051), Some(0x3D0480));
    r.eq("hw adv lock pc", hw(0x0600_0052), Some(0x0F0880));
    r.eq("hw adv task switcher", hw(0x0600_005A), Some(0x4C0580));
    r.eq("hw adv undo", hw(0x0600_0043), Some(0x1D0180));
    r.eq("hw double click unsupported", hw(0x0100_0016), None);
    r.eq("hw adv lock window unsupported", hw(0x0600_0061), None);
    r.eq("hw media unused code unsupported", hw(0x0400_002B), None);
    r.check(
        "hw every catalogue entry maps",
        FN_TABLE.iter().all(|f| hw(f.id).is_some()),
        "catalogue id without hardware code",
    );

    // ---- key record (0x04): index + 24-bit hardware value LE -------------
    r.eq(
        "key payload left",
        Link::key_payload(0, 0x00120),
        vec![0u8, 0x20, 0x01, 0x00],
    );
    r.eq(
        "key payload side",
        Link::key_payload(3, 0x00820),
        vec![3u8, 0x20, 0x08, 0x00],
    );
    r.eq(
        "key payload dpi",
        Link::key_payload(5, 0x00150),
        vec![5u8, 0x50, 0x01, 0x00],
    );
    r.eq(
        "default key order",
        s.keys,
        [
            FN_LEFT,
            FN_RIGHT,
            FN_MIDDLE,
            FN_BACKWARD,
            FN_FORWARD,
            FN_DPI_CYCLE,
        ],
    );
    r.eq(
        "old key id migration",
        migrate_old_fn(0x01140005),
        FN_BACKWARD,
    );
    r.eq(
        "old macro key migration",
        migrate_old_fn(0x05030000),
        macro_fn(3),
    );

    // ---- DPI (0x05) and stage colours (0x06) -----------------------------
    let d = Link::dpi_payload(&s);
    r.check(
        "dpi payload length",
        d.len() == 18,
        &format!("len {}", d.len()),
    );
    r.eq("dpi header (5 stages, active 2)", d[0], 0x25u8);
    r.eq("dpi stage mask", d[1], 0x1Fu8);
    // Wire stages carry sensor hardware codes, not raw DPI values:
    // 800 -> 7, 1600 -> 15, 3200 -> 31, 6400 -> 63, 12000 -> 119.
    r.eq("dpi stage1 lo", d[2], 0x07u8);
    r.eq("dpi stage1 hi", d[3], 0x00u8);
    r.eq("dpi stage2 code", u16::from_le_bytes([d[4], d[5]]), 15u16);
    r.eq("dpi stage3 code", u16::from_le_bytes([d[6], d[7]]), 31u16);
    r.eq("dpi stage4 code", u16::from_le_bytes([d[8], d[9]]), 63u16);
    r.eq("dpi stage5 lo", d[10], 0x77u8);
    r.eq("dpi stage5 hi", d[11], 0x00u8);
    r.eq("dpi hw code 3311 200", dpi_hw_code_for(0x3311, 200), 1u16);
    r.eq("dpi hw code 3311 800", dpi_hw_code_for(0x3311, 800), 7u16);
    r.eq(
        "dpi hw code 3311 12000",
        dpi_hw_code_for(0x3311, 12000),
        119u16,
    );
    r.eq("dpi hw code 3325 800", dpi_hw_code_for(0x3325, 800), 7u16);
    r.eq(
        "dpi hw code 3325 6400",
        dpi_hw_code_for(0x3325, 6400),
        52u16,
    );
    r.eq(
        "dpi hw code 3325 10000",
        dpi_hw_code_for(0x3325, 10000),
        59u16,
    );
    r.eq("dpi round 250", dpi_round(250), 300u16);
    r.eq("dpi round clamp low", dpi_round(50), 200u16);
    r.eq("dpi round clamp high", dpi_round(15000), 12000u16);
    r.eq(
        "default dpi colors match stock ms.ini",
        Settings::default().dpi_colors,
        DEFAULT_DPI_COLORS,
    );
    let s2 = Settings {
        dpi_count: 3,
        dpi_active: 4,
        ..Default::default()
    };
    let d2 = Link::dpi_payload(&s2);
    r.eq("dpi header clamped", d2[0], 0x33u8);
    r.eq("dpi mask for 3 stages", d2[1], 0x07u8);

    let mut colors = [[0u8; 3]; 5];
    colors[0] = [1, 2, 3];
    colors[1] = [4, 5, 6];
    let sc = Settings {
        dpi_count: 2,
        dpi_colors: colors,
        ..Default::default()
    };
    let cp = Link::dpi_color_payload(&sc);
    r.eq("dpi colour payload length", cp.len(), 24usize);
    r.eq("dpi colour stage1", &cp[0..3], &[1u8, 2, 3][..]);
    r.eq("dpi colour stage2", &cp[3..6], &[4u8, 5, 6][..]);
    r.check(
        "dpi colour tail zeroed",
        cp[6..].iter().all(|b| *b == 0),
        "tail not zero",
    );

    // ---- LED (0x08) per-mode layouts -------------------------------------
    let mut sl = Settings {
        led_speed: 2,
        led_color: [0, 169, 224],
        led_secondary: [140, 60, 255],
        led_effect: 1,
        ..Default::default()
    };
    let l1 = Link::led_payload(&sl);
    r.eq("led steady layout", l1, vec![1u8, 0x21, 0x00]);
    sl.led_effect = 2;
    r.eq(
        "led breathing layout",
        Link::led_payload(&sl),
        vec![2u8, 0x21, 1, 0, 169, 224],
    );
    sl.led_effect = 3;
    r.eq(
        "led single-colour layout",
        Link::led_payload(&sl),
        vec![3u8, 0x21, 0, 169, 224],
    );
    sl.led_effect = 4;
    r.eq(
        "led reactive layout",
        Link::led_payload(&sl),
        vec![4u8, 0x21],
    );
    sl.led_effect = 5;
    r.eq(
        "led streaming layout",
        Link::led_payload(&sl),
        vec![5u8, 0x21],
    );
    sl.led_effect = 6;
    let l6 = Link::led_payload(&sl);
    r.eq("led colourful length (no count byte)", l6.len(), 23usize);
    r.eq("led colourful header", &l6[0..2], &[6u8, 0x21][..]);
    r.eq("led colourful first colour", &l6[2..5], &[255u8, 0, 0][..]);
    sl.led_effect = 7;
    r.eq(
        "led dual-colour layout",
        Link::led_payload(&sl),
        vec![7u8, 0x21, 0, 169, 224, 140, 60, 255],
    );
    sl.led_effect = 0;
    r.eq("led off layout", Link::led_payload(&sl), vec![0u8, 0x20]);

    // ---- macro buffer (stock StMacro_To_HdMacro: 3 bytes per action) -----
    let m = &s.macros[0];
    let mut mm = m.clone();
    mm.actions = vec![
        Action {
            kind: ActKind::KeyDown,
            code: 0x41,
            delay: 0,
            vk_name: "A".into(),
        },
        Action {
            kind: ActKind::Delay,
            code: 0,
            delay: 250,
            vk_name: "延时".into(),
        },
        Action {
            kind: ActKind::KeyUp,
            code: 0x41,
            delay: 20,
            vk_name: "A".into(),
        },
    ];
    let buf = Link::macro_buffer(&mm);
    // Delay row folds into the preceding KeyDown: A down 250 ms, A up 20 ms.
    r.eq("macro encoded size", buf.len(), 6usize);
    r.eq(
        "macro keydown triple",
        &buf[0..3],
        &[0x30u8, 0xFA, 0x04][..],
    );
    r.eq("macro keyup triple", &buf[3..6], &[0xB0u8, 0x14, 0x04][..]);
    r.eq(
        "macro special mouse left",
        crate::macro_codec::encode_action(0x11, true, 10),
        Some([0x20u8, 0x0A, 0x01]),
    );
    r.eq(
        "macro special mouse right release",
        crate::macro_codec::encode_action(0x10, false, 0),
        Some([0xA0u8, 0x00, 0x02]),
    );
    r.eq(
        "macro special media mute",
        crate::macro_codec::encode_action(0xF4, true, 0),
        Some([0x10u8, 0x00, 0x10]),
    );
    r.eq(
        "macro keyboard F12",
        crate::macro_codec::encode_action(0x7B, true, 0x123),
        Some([0x31u8, 0x23, 0x45]),
    );
    r.eq(
        "macro unknown key dropped",
        crate::macro_codec::encode_action(0x99, true, 0),
        None,
    );
    r.eq(
        "macro delay clamp 12-bit",
        crate::macro_codec::encode_action(0x41, true, 5000),
        Some([0x3F, 0xFF, 0x04]),
    );
    let mut empty_delay = mm.clone();
    empty_delay.actions = vec![Action {
        kind: ActKind::Delay,
        code: 0,
        delay: 50,
        vk_name: "延时".into(),
    }];
    r.check(
        "macro delay-only encodes nothing",
        Link::macro_buffer(&empty_delay).is_empty(),
        "expected empty buffer",
    );
    r.check(
        "macro delay-only has no packets",
        Link::macro_packets(&empty_delay).is_empty(),
        "expected no packets",
    );
    // macro key: repeat=3, mode 0x20 | buffer id (slot 0 -> 1), low byte 0xA0
    let mut sm = Settings::default();
    sm.macros[0].actions = mm.actions.clone();
    sm.macros[0].repeat = 3;
    r.eq(
        "hw macro key",
        key_hw_value(macro_fn(1), &sm.macros),
        Some(0x0321A0),
    );
    sm.macros[0].trigger = 1;
    r.eq(
        "hw macro key hold mode",
        key_hw_value(macro_fn(1), &sm.macros),
        Some(0x0041A0),
    );
    sm.macros[0].trigger = 2;
    r.eq(
        "hw macro key until-press mode",
        key_hw_value(macro_fn(1), &sm.macros),
        Some(0x0011A0),
    );
    r.eq("macro_fn encoding", macro_fn(1), 0x0500_0001u32);
    r.eq("macro id decode", macro_id_of(macro_fn(4)), Some(4u16));
    let mut pm = sm.macros[0].clone();
    pm.trigger = 0;
    pm.repeat = 3;
    let pkts = Link::macro_packets(&pm);
    r.eq("macro packet count (7B / 26B)", pkts.len(), 1usize);
    r.eq("macro packet0 buffer id", pkts[0][0], 1u8);
    r.eq(
        "macro packet0 payload",
        &pkts[0][1..7],
        &[0x30u8, 0xFA, 0x04, 0xB0, 0x14, 0x04][..],
    );
    r.eq("macro packet0 len", pkts[0].len(), 7usize);

    // ---- settings round-trip --------------------------------------------
    let mut saved = Settings {
        led_color: [1, 2, 3],
        efficiency: true,
        light_off_move: true,
        wakeup: false,
        ..Default::default()
    };
    saved.dpi[0] = 2400;
    saved.keys[2] = 0x0400_0022;
    saved.macros[0].actions = mm.actions.clone();
    save(&saved);
    let back = load();
    r.eq("ini dpi round-trip", back.dpi[0], 2400u16);
    r.eq("ini led colour round-trip", back.led_color, [1u8, 2, 3]);
    r.eq("ini key round-trip", back.keys[2], 0x0400_0022u32);
    r.eq("ini bool round-trip", back.efficiency, true);
    r.eq("ini light-off-move round-trip", back.light_off_move, true);
    r.eq("ini wakeup round-trip", back.wakeup, false);
    r.eq("ini macro round-trip", back.macros[0].actions.len(), 3usize);
    r.eq("ini macro count round-trip", back.macros.len(), 10usize);

    // ---- legacy settings migration --------------------------------------
    let legacy = "[meta]\nversion=1\n[dpi]\ncount=5\nactive=1\n\
stage0=800,0,169,224\nstage1=1600,46,204,143\n\
stage2=3200,255,196,61\nstage3=6400,255,107,107\n\
stage4=12000,167,108,255\n";
    let migrated = load_from_text(legacy);
    r.eq(
        "legacy dpi palette migrates to stock",
        migrated.dpi_colors,
        DEFAULT_DPI_COLORS,
    );
    r.eq("legacy dpi value preserved", migrated.dpi[0], 800u16);

    // ---- status report (0x30) parsing -----------------------------------
    let mut pkt = [0u8; 26];
    pkt[0..4].copy_from_slice(&IDENTIFY);
    pkt[4] = 0x2A;
    pkt[5] = 0x01;
    pkt[8] = 0x11;
    pkt[9] = 0x32;
    pkt[11] = 87;
    pkt[12] = 1;
    pkt[14] = 1;
    match parse_info(&pkt) {
        Some(info) => {
            r.eq("status identify", info.identify, IDENTIFY);
            r.eq("status firmware", info.fw, 0x012Au16);
            r.eq("status sensor code", info.sensor_code, 0x11u8);
            r.eq("status sensor model", info.sensor, 0x3311u16);
            r.eq("status active stage", info.active_stage, Some(2u8));
            r.eq("status stage count", info.stage_count, Some(2u8));
            r.eq("status battery", info.power, 87u8);
            r.eq("status charging", info.charging, 1u8);
            r.eq("status online", info.online, true);
        }
        None => r.check("status report parses", false, "parse_info returned None"),
    }
    r.eq("sensor code 0x11 -> 0x3311", sensor_model(0x11), 0x3311u16);
    r.eq("sensor code 0x25 -> 0x3325", sensor_model(0x25), 0x3325u16);
    r.eq("sensor code unknown -> 0", sensor_model(0x7F), 0u16);
    let labels: std::collections::BTreeSet<String> = [
        SettingItem::Dpi,
        SettingItem::DpiColors,
        SettingItem::Led,
        SettingItem::Key(0),
        SettingItem::Key(1),
        SettingItem::Macro(0),
        SettingItem::Macro(1),
        SettingItem::Rate,
        SettingItem::Debounce,
        SettingItem::Lod,
        SettingItem::Ripple,
        SettingItem::AngleSnap,
        SettingItem::MotionSync,
        SettingItem::Efficiency,
        SettingItem::Sleep,
        SettingItem::Wakeup,
    ]
    .into_iter()
    .map(SettingItem::label)
    .collect();
    r.eq("setting item labels unique", labels.len(), 16usize);
    for (item, cmd) in [
        (SettingItem::Dpi, 0x05u8),
        (SettingItem::DpiColors, 0x06),
        (SettingItem::Led, 0x08),
        (SettingItem::Key(2), 0x04),
        (SettingItem::Macro(1), 0x0E),
        (SettingItem::Rate, 0x07),
        (SettingItem::Debounce, 0x0A),
        (SettingItem::Lod, 0x09),
        (SettingItem::Ripple, 0x10),
        (SettingItem::AngleSnap, 0x11),
        (SettingItem::MotionSync, 0x12),
        (SettingItem::Efficiency, 0x13),
        (SettingItem::Sleep, 0x0B),
        (SettingItem::Wakeup, 0x0C),
    ] {
        r.eq(
            &format!("setting item {:?} command", item),
            item.command(),
            cmd,
        );
    }

    // ---- appearance preferences -----------------------------------------
    r.eq(
        "theme mode system follows dark",
        ThemeMode::System.resolve(true),
        true,
    );
    r.eq(
        "theme mode system follows light",
        ThemeMode::System.resolve(false),
        false,
    );
    r.eq(
        "theme mode manual light override",
        ThemeMode::Light.resolve(true),
        false,
    );
    r.eq(
        "theme mode manual dark override",
        ThemeMode::Dark.resolve(false),
        true,
    );
    r.eq(
        "theme mode key parse",
        ThemeMode::from_key(" Dark "),
        ThemeMode::Dark,
    );
    r.eq(
        "theme mode unknown key falls back",
        ThemeMode::from_key("auto"),
        ThemeMode::System,
    );
    r.eq(
        "palette index clamps high",
        UiPrefs {
            mode: ThemeMode::System,
            palette: 250,
        }
        .palette_index(),
        PALETTES.len() - 1,
    );
    let original_prefs = load_prefs();
    let prefs = UiPrefs {
        mode: ThemeMode::Light,
        palette: 3,
    };
    save_prefs(&prefs);
    let back_prefs = load_prefs();
    r.eq(
        "appearance mode round-trip",
        back_prefs.mode,
        ThemeMode::Light,
    );
    r.eq("appearance palette round-trip", back_prefs.palette, 3u8);
    save_prefs(&original_prefs);

    // ---- HID FFI layout and interface selection -------------------------
    r.eq(
        "HIDP_CAPS size matches Win32",
        core::mem::size_of::<HIDP_CAPS>(),
        64usize,
    );
    r.eq(
        "HIDP_CAPS NumberInputButtonCaps offset",
        core::mem::offset_of!(HIDP_CAPS, NumberInputButtonCaps),
        0x2Eusize,
    );
    r.eq(
        "HIDP_CAPS NumberFeatureButtonCaps offset",
        core::mem::offset_of!(HIDP_CAPS, NumberFeatureButtonCaps),
        0x3Ausize,
    );
    r.eq(
        "SP_DEVICE_INTERFACE_DETAIL_DATA cbSize",
        DETAIL_CBSIZE,
        if cfg!(target_pointer_width = "64") {
            8u32
        } else {
            6u32
        },
    );
    let mut d_vendor = DeviceRef {
        path: String::from("vendor"),
        vid: VID,
        pid: PID_WIRED,
        usage_page: 0xFF00,
        usage: 0x01,
        input_len: 33,
        output_len: 33,
        feature_len: 33,
    };
    let d_mouse = DeviceRef {
        path: String::from("mouse"),
        usage_page: 0x01,
        usage: 0x02,
        input_len: 8,
        output_len: 0,
        feature_len: 0,
        ..d_vendor.clone()
    };
    r.eq(
        "vendor HID collection ranks first",
        d_vendor.interface_rank(),
        (0u8, 0u8),
    );
    r.eq(
        "standard mouse collection ranks below vendor",
        d_mouse.interface_rank(),
        (1u8, 2u8),
    );
    d_vendor.usage_page = 0x01;
    d_vendor.feature_len = 0;
    d_vendor.input_len = 33;
    r.eq(
        "long input report ranks above short",
        d_vendor.interface_rank(),
        (1u8, 1u8),
    );

    // Never leave test values in the user's real settings file.
    save(&original);

    r.log
        .push_str(&format!("\n{} passed, {} failed\n", r.pass, r.fail));
    let ok = r.fail == 0;
    let path = std::env::var("AZZOR_SELFTEST_LOG").unwrap_or_else(|_| String::from("selftest.log"));
    let _ = std::fs::write(&path, &r.log);
    let _ = std::fs::write(format!("{}.txt", path.trim_end_matches(".log")), &r.log);
    if ok {
        0
    } else {
        1
    }
}
