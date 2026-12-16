//! Macro editor page: macro list, action list and key-pick dialog.

use tessera_components::alignment::{CrossAxisAlignment, MainAxisAlignment};
use tessera_components::column::column;
use tessera_components::flow_row::flow_row;
use tessera_components::md3::button::button;
use tessera_components::md3::chip::chip;
use tessera_components::md3::modifier::ModifierExt as _;
use tessera_components::md3::scrollable::ScrollableController;
use tessera_components::md3::text::text;
use tessera_components::row::row;
use tessera_components::spacer::spacer;
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{remember, Dp, Modifier, State};

use super::state::*;
use super::widgets::section;
use crate::model::*;

const LETTERS: [(&str, u16); 26] = [
    ("A", 0x41),
    ("B", 0x42),
    ("C", 0x43),
    ("D", 0x44),
    ("E", 0x45),
    ("F", 0x46),
    ("G", 0x47),
    ("H", 0x48),
    ("I", 0x49),
    ("J", 0x4A),
    ("K", 0x4B),
    ("L", 0x4C),
    ("M", 0x4D),
    ("N", 0x4E),
    ("O", 0x4F),
    ("P", 0x50),
    ("Q", 0x51),
    ("R", 0x52),
    ("S", 0x53),
    ("T", 0x54),
    ("U", 0x55),
    ("V", 0x56),
    ("W", 0x57),
    ("X", 0x58),
    ("Y", 0x59),
    ("Z", 0x5A),
];
const DIGITS: [(&str, u16); 10] = [
    ("1", 0x31),
    ("2", 0x32),
    ("3", 0x33),
    ("4", 0x34),
    ("5", 0x35),
    ("6", 0x36),
    ("7", 0x37),
    ("8", 0x38),
    ("9", 0x39),
    ("0", 0x30),
];
const FKEYS: [(&str, u16); 12] = [
    ("F1", 0x70),
    ("F2", 0x71),
    ("F3", 0x72),
    ("F4", 0x73),
    ("F5", 0x74),
    ("F6", 0x75),
    ("F7", 0x76),
    ("F8", 0x77),
    ("F9", 0x78),
    ("F10", 0x79),
    ("F11", 0x7A),
    ("F12", 0x7B),
];
const SPECIAL: [(&str, u16); 12] = [
    ("Space", 0x20),
    ("Enter", 0x0D),
    ("Esc", 0x1B),
    ("Tab", 0x09),
    ("Backspace", 0x08),
    ("Delete", 0x2E),
    ("Up", 0x26),
    ("Down", 0x28),
    ("Left", 0x25),
    ("Right", 0x27),
    ("Home", 0x24),
    ("End", 0x23),
];

fn kind_name(k: ActKind) -> &'static str {
    match k {
        ActKind::KeyDown => "按下",
        ActKind::KeyUp => "抬起",
        ActKind::MouseDown => "鼠标按下",
        ActKind::MouseUp => "鼠标抬起",
        ActKind::Delay => "延时",
    }
}

const MAX_MACRO_ACTIONS: usize = 158;

fn record_key(st: State<UiState>, name: &'static str, vk: u16) {
    let idx = st.with(|v| v.sel_macro);
    edit_local_setting(st, move |s| {
        if let Some(m) = s.macros.get_mut(idx) {
            if m.actions.len() + 2 > MAX_MACRO_ACTIONS {
                return;
            }
            m.actions.push(Action {
                kind: ActKind::KeyDown,
                code: vk,
                delay: 0,
                vk_name: name.to_string(),
            });
            m.actions.push(Action {
                kind: ActKind::KeyUp,
                code: vk,
                delay: 20,
                vk_name: name.to_string(),
            });
        }
    });
}

fn record_mouse_button(st: State<UiState>, name: &'static str, code: u16) {
    let idx = st.with(|v| v.sel_macro);
    edit_local_setting(st, move |s| {
        if let Some(m) = s.macros.get_mut(idx) {
            if m.actions.len() + 2 > MAX_MACRO_ACTIONS {
                return;
            }
            m.actions.push(Action {
                kind: ActKind::MouseDown,
                code,
                delay: 0,
                vk_name: name.to_string(),
            });
            m.actions.push(Action {
                kind: ActKind::MouseUp,
                code,
                delay: 20,
                vk_name: name.to_string(),
            });
        }
    });
}

fn key_row(st: State<UiState>, keys: &'static [(&'static str, u16)]) {
    flow_row()
        .modifier(Modifier::new().fill_max_width())
        .item_spacing(Dp(6.0))
        .line_spacing(Dp(4.0))
        .children(move || {
            for (name, vk) in keys {
                let st1 = st;
                let n = *name;
                let code = *vk;
                button()
                    .tonal()
                    .on_click(move || record_key(st1, n, code))
                    .child(move || text(n.to_string()).size(Dp(13.0)));
            }
        });
}

fn trigger_label(trigger: u8, repeat: u8) -> String {
    match trigger {
        1 => "按住循环".to_string(),
        2 => "按键终止".to_string(),
        _ => format!("按次数循环 ×{}", repeat.max(1)),
    }
}

fn selected_macro(st: State<UiState>) -> Macro {
    let s = st.with(|v| v.s.clone());
    let sel = st
        .with(|v| v.sel_macro)
        .min(s.macros.len().saturating_sub(1));
    s.macros.get(sel).cloned().unwrap_or(Macro {
        id: 1,
        name: "宏".into(),
        actions: Vec::new(),
        slot: 0,
        repeat: 1,
        trigger: 0,
    })
}

pub fn page_macros(st: State<UiState>, rt: State<Runtime>) {
    let capture_open = st.with(|v| v.capture_dialog);

    column()
        .modifier(Modifier::new().fill_max_size())
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .children(move || {
            if capture_open {
                section()
                    .title("录入按键")
                    .subtitle("点击下方按键即可追加到当前宏（按下 + 抬起），完成后点击「完成」")
                    .child(move || {
                        key_row(st, &LETTERS[0..13]);
                        key_row(st, &LETTERS[13..26]);
                        key_row(st, &DIGITS);
                        key_row(st, &FKEYS[0..6]);
                        key_row(st, &FKEYS[6..12]);
                        key_row(st, &SPECIAL[0..6]);
                        key_row(st, &SPECIAL[6..12]);
                        flow_row()
                            .modifier(Modifier::new().fill_max_width())
                            .item_spacing(Dp(6.0))
                            .line_spacing(Dp(4.0))
                            .children(move || {
                                for (name, code) in [("鼠标左键", 0x11u16), ("鼠标右键", 0x10), ("鼠标中键", 0x12)] {
                                    let st1 = st;
                                    button()
                                        .tonal()
                                        .on_click(move || record_mouse_button(st1, name, code))
                                        .child(move || text(name.to_string()).size(Dp(13.0)));
                                }
                            });
                        spacer().modifier(Modifier::new().height(Dp(12.0)));
                        let st6 = st;
                        button()
                            .filled()
                            .on_click(move || st6.with_mut(|u| u.capture_dialog = false))
                            .child(|| text("完成".to_string()).size(Dp(14.0)));
                    });
            } else {
                row()
                    .modifier(Modifier::new().fill_max_size())
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .children(move || {
                        column()
                            .modifier(Modifier::new().width(Dp(250.0)))
                            .children(move || {
                        section()
                            .title("宏列表")
                            .subtitle("共 10 个宏槽位")
                            .child(move || {
                                let scroll = remember(ScrollableController::new);
                                column()
                                    .modifier(
                                        Modifier::new()
                                            .width(Dp(210.0))
                                            .height(Dp(480.0))
                                            .vertical_scroll(scroll),
                                    )
                                    .children(move || {
                                        let s = st.with(|v| v.s.clone());
                                        let sel = st.with(|v| v.sel_macro).min(9);
                                        for (i, m) in s.macros.iter().enumerate() {
                                            let st1 = st;
                                            chip()
                                                .filter(format!("{}  ({})", m.name, m.actions.len()))
                                                .selected(sel == i)
                                                .on_click(move || st1.with_mut(|u| u.sel_macro = i));
                                        }
                                    });
                            });
                        });
                        spacer().modifier(Modifier::new().width(Dp(16.0)));
                        let m_head = selected_macro(st);
                        let m_name = m_head.name.clone();
                        let m_count = m_head.actions.len();
                        let m_slot = m_head.slot;
                        let m_repeat = m_head.repeat;
                        let m_trigger = m_head.trigger;
                        column()
                            .modifier(Modifier::new().weight(1.0))
                            .cross_axis_alignment(CrossAxisAlignment::Start)
                            .children(move || {
                                section()
                                    .title(m_name.clone())
                                    .subtitle(format!(
                                        "{} 个动作 · 槽位 {} · {}",
                                        m_count,
                                        m_slot + 1,
                                        trigger_label(m_trigger, m_repeat)
                                    ))
                                    .child(move || {
                                        row()
                                            .modifier(Modifier::new().fill_max_width())
                                            .cross_axis_alignment(CrossAxisAlignment::Center)
                                            .children(move || {
                                                let st1 = st;
                                                button()
                                                    .filled()
                                                    .on_click(move || {
                                                        st1.with_mut(|u| u.capture_dialog = true)
                                                    })
                                                    .child(|| text("录入按键".to_string()).size(Dp(14.0)));
                                                spacer().modifier(Modifier::new().width(Dp(8.0)));
                                                let st2 = st;
                                                button()
                                                    .tonal()
                                                    .on_click(move || {
                                                        let idx = st2.with(|v| v.sel_macro);
                                                        edit_local_setting(st2, move |s| {
                                                            if let Some(mm) = s.macros.get_mut(idx) {
                                                                if let Some(last) = mm.actions.last_mut() {
                                                                    if last.kind == ActKind::Delay {
                                                                        last.delay = last
                                                                            .delay
                                                                            .saturating_add(50)
                                                                            .min(9999);
                                                                        last.vk_name =
                                                                            format!("延时 {}ms", last.delay);
                                                                        return;
                                                                    }
                                                                }
                                                                mm.actions.push(Action {
                                                                    kind: ActKind::Delay,
                                                                    code: 0,
                                                                    delay: 50,
                                                                    vk_name: "延时 50ms".into(),
                                                                });
                                                            }
                                                        });
                                                    })
                                                    .child(|| text("插入延时".to_string()).size(Dp(14.0)));
                                                spacer().modifier(Modifier::new().width(Dp(8.0)));
                                                let st3 = st;
                                                button()
                                                    .outlined()
                                                    .on_click(move || {
                                                        let idx = st3.with(|v| v.sel_macro);
                                                        edit_local_setting(st3, move |s| {
                                                            if let Some(mm) = s.macros.get_mut(idx) {
                                                                mm.actions.clear();
                                                            }
                                                        });
                                                    })
                                                    .child(|| text("清空".to_string()).size(Dp(14.0)));
                                                spacer().modifier(Modifier::new().width(Dp(8.0)));
                                                let st4 = st;
                                                let rt4 = rt;
                                                button()
                                                    .filled()
                                                    .on_click(move || {
                                                        push_macro(st4, rt4, st4.with(|v| v.sel_macro))
                                                    })
                                                    .child(|| text("下发到鼠标".to_string()).size(Dp(14.0)));
                                            });
                                        spacer().modifier(Modifier::new().height(Dp(8.0)));
                                        row()
                                            .modifier(Modifier::new().fill_max_width())
                                            .cross_axis_alignment(CrossAxisAlignment::Center)
                                            .children(move || {
                                                text("触发".to_string()).size(Dp(13.0));
                                                spacer().modifier(Modifier::new().width(Dp(6.0)));
                                                for (label, mode) in [
                                                    ("按次数循环", 0u8),
                                                    ("按住循环", 1u8),
                                                    ("按键终止", 2u8),
                                                ] {
                                                    let st5 = st;
                                                    chip()
                                                        .filter(label)
                                                        .selected(m_trigger == mode)
                                                        .on_click(move || {
                                                            let idx = st5.with(|v| v.sel_macro);
                                                            edit_local_setting(st5, move |s| {
                                                                if let Some(mm) = s.macros.get_mut(idx) {
                                                                    mm.trigger = mode;
                                                                }
                                                            });
                                                        });
                                                }
                                                spacer().modifier(Modifier::new().width(Dp(12.0)));
                                                text("次数".to_string()).size(Dp(13.0));
                                                spacer().modifier(Modifier::new().width(Dp(6.0)));
                                                for n in [1u8, 2, 3, 5, 10] {
                                                    let st5 = st;
                                                    chip()
                                                        .filter(format!("{}", n))
                                                        .selected(m_repeat == n)
                                                        .enabled(m_trigger == 0)
                                                        .on_click(move || {
                                                            let idx = st5.with(|v| v.sel_macro);
                                                            edit_local_setting(st5, move |s| {
                                                                if let Some(mm) = s.macros.get_mut(idx) {
                                                                    mm.repeat = n;
                                                                }
                                                            });
                                                        });
                                                }
                                            });
                                        spacer().modifier(Modifier::new().height(Dp(12.0)));
                                        let m = selected_macro(st);
                                        if m.actions.is_empty() {
                                            column()
                                                .modifier(
                                                    Modifier::new()
                                                        .fill_max_width()
                                                        .height(Dp(300.0))
                                                        .padding_all(Dp(20.0)),
                                                )
                                                .main_axis_alignment(MainAxisAlignment::Center)
                                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                                .children(|| {
                                                    text("还没有动作".to_string()).size(Dp(20.0));
                                                    text(
                                                        "点击上方「录入按键」，在弹窗中选择要录进宏的按键"
                                                            .to_string(),
                                                    )
                                                    .size(Dp(13.0));
                                                    text("点击任意动作行可删除 · 支持插入延时".to_string())
                                                        .size(Dp(12.0));
                                                });
                                        } else {
                                            let scroll = remember(ScrollableController::new);
                                            column()
                                                .modifier(
                                                    Modifier::new()
                                                        .fill_max_width()
                                                        .height(Dp(360.0))
                                                        .vertical_scroll(scroll),
                                                )
                                                .cross_axis_alignment(CrossAxisAlignment::Start)
                                                .children(move || {
                                                    let m = selected_macro(st);
                                                    for (i, a) in m.actions.iter().enumerate() {
                                                        let st5 = st;
                                                        let label = if a.kind == ActKind::Delay {
                                                            format!(
                                                                "{:>2}. {} · {} ms          ✕",
                                                                i + 1,
                                                                kind_name(a.kind),
                                                                a.delay
                                                            )
                                                        } else {
                                                            format!(
                                                                "{:>2}. {} · {}          ✕",
                                                                i + 1,
                                                                kind_name(a.kind),
                                                                a.vk_name
                                                            )
                                                        };
                                                        button()
                                                            .text()
                                                            .on_click(move || {
                                                                let idx = st5.with(|v| v.sel_macro);
                                                                edit_local_setting(st5, move |s| {
                                                                    if let Some(mm) =
                                                                        s.macros.get_mut(idx)
                                                                    {
                                                                        if i < mm.actions.len() {
                                                                            mm.actions.remove(i);
                                                                        }
                                                                    }
                                                                });
                                                            })
                                                            .child(move || {
                                                                text(label.clone()).size(Dp(13.0))
                                                            });
                                                    }
                                                });
                                        }
                                    });
                            });
                    });
            }
        });
}
