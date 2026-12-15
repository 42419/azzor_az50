//! Headless self-test.
//!
//! Runs with `AZZOR_SELFTEST=1 AZZOR.exe`. It checks the wire encoders against
//! the values recovered from the original binary, round-trips the settings file
//! and then drives the real UI by feeding synthetic clicks into `App::paint`.
//! Exit code 0 means every check passed.

use crate::device::Link;
use crate::draw::Canvas;
use crate::model::*;
use crate::sys::*;
use crate::ui::{App, Page};

struct Report {
    pass: u32,
    fail: u32,
    log: String,
}

impl Report {
    fn new() -> Report {
        Report { pass: 0, fail: 0, log: String::new() }
    }

    fn check(&mut self, name: &str, ok: bool, detail: &str) {
        if ok {
            self.pass += 1;
            self.log.push_str(&format!("PASS  {}\n", name));
        } else {
            self.fail += 1;
            self.log.push_str(&format!("FAIL  {}  ({})\n", name, detail));
        }
    }

    fn eq<T: PartialEq + core::fmt::Debug>(&mut self, name: &str, got: T, want: T) {
        let ok = got == want;
        let d = format!("got {:?}, want {:?}", got, want);
        self.check(name, ok, &d);
    }
}

fn hex(b: &[u8]) -> String {
    let mut s = String::new();
    for x in b.iter().take(24) {
        s.push_str(&format!("{:02X} ", x));
    }
    s
}

pub fn run() -> i32 {
    let mut r = Report::new();
    r.log.push_str("AZZOR AZ50 self-test\n====================\n");

    // ---- wire encoders -------------------------------------------------
    r.eq("rate 125", Link::rate_byte(125), 8u8);
    r.eq("rate 250", Link::rate_byte(250), 4u8);
    r.eq("rate 500", Link::rate_byte(500), 2u8);
    r.eq("rate 1000", Link::rate_byte(1000), 1u8);
    r.eq("lod byte (1mm)", Link::lod_payload(1), [2u8, 0u8]);
    r.eq("lod byte (2mm)", Link::lod_payload(2), [3u8, 0u8]);
    r.eq("key payload (simple)", Link::key_payload(1, 0x01110000), vec![1u8, 0x01, 0x11]);
    r.eq("key payload (side button)", Link::key_payload(4, 0x01140005), vec![4u8, 0x01, 0x14, 0x00, 0x05]);
    r.eq("key payload (dpi key)", Link::key_payload(6, 0x08AA0000), vec![6u8, 0x08, 0xAA]);

    let s = Settings::default();
    let d = Link::dpi_payload(&s);
    r.check("dpi payload length", d.len() == 18, &format!("len {}", d.len()));
    r.eq("dpi header (5 stages, active 2)", d[0], 0x25u8);
    r.eq("dpi stage mask", d[1], 0x1Fu8);
    r.eq("dpi stage1 lo", d[2], 0x20u8); // 800 = 0x0320
    r.eq("dpi stage1 hi", d[3], 0x03u8);
    r.eq("dpi stage5 lo", d[10], 0xE0u8); // 12000 = 0x2EE0
    r.eq("dpi stage5 hi", d[11], 0x2Eu8);
    r.eq("dpi colour payload length", Link::dpi_color_payload(&s).len(), 24usize);
    r.eq("dpi colour first stage R", Link::dpi_color_payload(&s)[0], 0u8);

    let s2 = Settings { dpi_count: 3, dpi_active: 4, ..Default::default() };
    let d2 = Link::dpi_payload(&s2);
    r.eq("dpi header clamped", d2[0], 0x33u8);
    r.eq("dpi mask for 3 stages", d2[1], 0x07u8);

    let s3 = Settings { led_effect: 3, led_speed: 2, ..Default::default() };
    let l1 = Link::led_payload(&s3, 1);
    let l2 = Link::led_payload(&s3, 2);
    r.eq("led v1 mode byte", l1[0], 3u8);
    r.eq("led v1 speed/on byte", l1[1], 0x21u8);
    r.eq("led v1 carries primary colour", &l1[2..5], &[0u8, 169, 224][..]);
    r.eq("led v2 packs speed in high nibble", l2[0], 0x23u8);
    r.check("led payloads non empty", !l1.is_empty() && !l2.is_empty(), &hex(&l1));

    let m = &s.macros[0];
    let mut mm = m.clone();
    mm.actions = vec![
        Action { kind: ActKind::KeyDown, code: 0x41, delay: 0, vk_name: "A".into() },
        Action { kind: ActKind::Delay, code: 0, delay: 250, vk_name: "延时".into() },
        Action { kind: ActKind::KeyUp, code: 0x41, delay: 20, vk_name: "A".into() },
    ];
    let buf = Link::macro_buffer(&mm);
    r.eq("macro buffer size", buf.len(), 680usize);
    r.eq("macro header magic", buf[0], 1u8);
    r.eq("macro action count lo", buf[4], 3u8);
    r.eq("macro record0 type", buf[48], ActKind::KeyDown as u8 + 1);
    r.eq("macro record0 code", buf[49], 0x41u8);
    r.eq("macro record1 delay lo", buf[52 + 2], 250u8);
    r.eq("macro record2 type", buf[56], ActKind::KeyUp as u8 + 1);

    // ---- settings round-trip -------------------------------------------
    let mut saved = Settings::default();
    saved.dpi[0] = 2400;
    saved.led_color = [1, 2, 3];
    saved.keys[2] = 0x02000005;
    saved.efficiency = true;
    saved.macros[0].actions = mm.actions.clone();
    save(&saved);
    let back = load();
    r.eq("ini dpi round-trip", back.dpi[0], 2400u16);
    r.eq("ini led colour round-trip", back.led_color, [1u8, 2, 3]);
    r.eq("ini key round-trip", back.keys[2], 0x02000005u32);
    r.eq("ini bool round-trip", back.efficiency, true);
    r.eq("ini macro round-trip", back.macros[0].actions.len(), 3usize);
    r.eq("ini macro count round-trip", back.macros.len(), 10usize);

    // ---- UI driven by simulated clicks ---------------------------------
    let screen = unsafe { GetDC(core::ptr::null_mut()) };
    let mem = unsafe { CreateCompatibleDC(screen) };
    let bmp = unsafe { CreateCompatibleBitmap(screen, 1180, 780) };
    unsafe { SelectObject(mem, bmp) };
    if screen.is_null() || mem.is_null() || bmp.is_null() {
        r.check("gdi surfaces", false, "CreateCompatibleDC/Bitmap failed");
    } else {
        let mut cv = Canvas::new(mem, 1180, 780);
        let mut app = App::new(1.0);
        app.s = Settings::default();

        macro_rules! click {
            ($x:expr, $y:expr) => {{
                app.mouse = ($x, $y);
                app.clicked = true;
                app.paint(&mut cv);
                app.clicked = false;
                app.paint(&mut cv);
            }};
        }

        app.paint(&mut cv);
        r.check("first paint ok", app.paints >= 1, "no paint");

        click!(60, 162);
        r.eq("nav -> DPI page", app.page, Page::Dpi);
        click!(1073, 375);
        r.eq("dpi stage chip selects stage 3", app.s.dpi_active, 2u8);
        click!(1073, 301);
        r.eq("dpi stage chip selects stage 2", app.s.dpi_active, 1u8);

        click!(60, 208);
        r.eq("nav -> lighting page", app.page, Page::Lighting);
        click!(493, 176);
        r.eq("lighting picks breathing mode", app.s.led_effect, 2u8);
        click!(399, 176);
        r.eq("lighting picks steady mode", app.s.led_effect, 1u8);
        click!(320, 592);
        r.eq("quick colour swatch applies", app.s.led_color, [46u8, 204, 143]);

        click!(60, 254);
        r.eq("nav -> buttons page", app.page, Page::Buttons);
        click!(334, 405);
        r.eq("hotspot 4 selects side button back", app.sel_key, 3usize);

        click!(60, 300);
        r.eq("nav -> macros page", app.page, Page::Macros);
        click!(350, 240);
        r.eq("macro 2 selected", app.sel_macro, 1usize);
        click!(884, 147);
        r.eq("record button enters capture mode", app.capturing, true);
        app.capturing = false;

        click!(60, 346);
        r.eq("nav -> advanced page", app.page, Page::Advanced);
        let was = app.s.efficiency;
        click!(640, 659);
        r.eq("efficiency toggle flips", app.s.efficiency, !was);
        click!(613, 207);
        r.eq("polling rate 250 selected", app.s.rate, 250u16);
        click!(846, 331);
        r.eq("lod 2 mm selected", app.s.lod, 2u8);

        click!(60, 116);
        r.eq("nav -> device page", app.page, Page::Device);
        click!(957, 673);
        r.eq("factory reset opens confirm dialog", app.confirm_reset, true);
        click!(500, 445);
        r.eq("cancel closes dialog", app.confirm_reset, false);

        unsafe {
            DeleteObject(bmp);
            DeleteDC(mem);
            ReleaseDC(core::ptr::null_mut(), screen);
        }
    }

    r.log.push_str(&format!("\n{} passed, {} failed\n", r.pass, r.fail));
    let ok = r.fail == 0;
    let path = std::env::var("AZZOR_SELFTEST_LOG").unwrap_or_else(|_| String::from("selftest.log"));
    let _ = std::fs::write(&path, &r.log);
    let _ = std::fs::write(format!("{}.txt", path.trim_end_matches(".log")), &r.log);
    if ok { 0 } else { 1 }
}