//! Lighting page: effect mode, speed, primary/secondary colours, presets.

use tessera_components::alignment::{CrossAxisAlignment, MainAxisAlignment};
use tessera_components::column::column;
use tessera_components::flow_row::flow_row;
use tessera_components::image::image;
use tessera_components::md3::button::button;
use tessera_components::md3::chip::chip;
use tessera_components::md3::slider::{slider, SliderSize};
use tessera_components::md3::text::text;
use tessera_components::row::row;
use tessera_components::spacer::spacer;
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Dp, Modifier, State};

use super::state::*;
use super::theme::rgb;
use super::widgets::section;
use crate::model::SettingItem;
use crate::util::{hex, CHANNEL_LABELS};

pub fn page_lighting(st: State<UiState>) {
    column()
        .modifier(Modifier::new().fill_max_size())
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .children(move || {
            row()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .children(move || {
                    column()
                        .modifier(Modifier::new().weight(1.0))
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .children(move || {
                            section()
                                .title("灯效模式")
                                .subtitle("选择灯光效果，实时下发至鼠标")
                                .child(move || {
                                    let eff = st.with(|v| v.s.led_effect);
                                    flow_row()
                                        .modifier(Modifier::new().fill_max_width())
                                        .item_spacing(Dp(6.0))
                                        .line_spacing(Dp(4.0))
                                        .children(move || {
                                            for (i, name) in EFFECTS.iter().enumerate() {
                                                let st1 = st;
                                                chip()
                                                    .filter(*name)
                                                    .selected(eff as usize == i)
                                                    .on_click(move || {
                                                        edit_setting(
                                                            st1,
                                                            SettingItem::Led,
                                                            move |s| {
                                                                if s.led_effect != i as u8 {
                                                                    s.led_effect = i as u8;
                                                                }
                                                            },
                                                        );
                                                    });
                                            }
                                        });
                                    spacer().modifier(Modifier::new().height(Dp(12.0)));
                                    row()
                                        .modifier(Modifier::new().fill_max_width())
                                        .cross_axis_alignment(CrossAxisAlignment::Center)
                                        .children(move || {
                                            let s = st.with(|v| v.s.clone());
                                            text("速度".to_string()).size(Dp(14.0));
                                            spacer().modifier(Modifier::new().width(Dp(16.0)));
                                            let st2 = st;
                                            slider(s.led_speed.min(15) as f32 / 15.0)
                                                .size(SliderSize::Medium)
                                                .steps(16)
                                                .modifier(Modifier::new().weight(1.0))
                                                .on_change(move |x| {
                                                    let v =
                                                        (x.clamp(0.0, 1.0) * 15.0).round() as u8;
                                                    edit_setting(st2, SettingItem::Led, move |s| {
                                                        if s.led_speed != v {
                                                            s.led_speed = v;
                                                        }
                                                    });
                                                });
                                            spacer().modifier(Modifier::new().width(Dp(12.0)));
                                            text(format!("{}", s.led_speed)).size(Dp(14.0));
                                        });
                                });
                            spacer().modifier(Modifier::new().height(Dp(14.0)));
                            section()
                                .title("颜色")
                                .subtitle("主色用于单色模式，副色用于双色模式")
                                .child(move || {
                                    let s = st.with(|v| v.s.clone());
                                    color_block(st, "主色", 0, s.led_color);
                                    spacer().modifier(Modifier::new().height(Dp(10.0)));
                                    color_block(st, "副色", 1, s.led_secondary);
                                    spacer().modifier(Modifier::new().height(Dp(10.0)));
                                    text("快速配色 · 点击应用到主色".to_string()).size(Dp(13.0));
                                    spacer().modifier(Modifier::new().height(Dp(6.0)));
                                    let cur_color = s.led_color;
                                    flow_row()
                                        .modifier(Modifier::new().fill_max_width())
                                        .item_spacing(Dp(6.0))
                                        .line_spacing(Dp(4.0))
                                        .max_items_per_line(5)
                                        .children(move || {
                                            for c in PRESETS {
                                                let st3 = st;
                                                let picked = cur_color == c;
                                                button()
                                                    .filled()
                                                    .selected(picked)
                                                    .on_click(move || {
                                                        edit_setting(
                                                            st3,
                                                            SettingItem::Led,
                                                            move |s| {
                                                                s.led_color = c;
                                                                if s.led_effect == 0 {
                                                                    s.led_effect = 1;
                                                                }
                                                            },
                                                        );
                                                    })
                                                    .child(move || {
                                                        text("●".to_string())
                                                            .size(Dp(20.0))
                                                            .color(rgb(c));
                                                    });
                                            }
                                        });
                                });
                            spacer().modifier(Modifier::new().height(Dp(12.0)));
                            section()
                                .title("提示")
                                .subtitle(
                                    "同时作用于 LOGO、左右灯带与滚轮灯环；关闭灯效可延长无线续航",
                                )
                                .child(|| {});
                        });
                    spacer().modifier(Modifier::new().width(Dp(16.0)));
                    column()
                        .modifier(Modifier::new().width(Dp(300.0)))
                        .children(move || {
                            section()
                                .title("实时预览")
                                .subtitle("鼠标外观与当前配色")
                                .child(move || {
                                    column()
                                        .modifier(Modifier::new().fill_max_width())
                                        .main_axis_alignment(MainAxisAlignment::Center)
                                        .cross_axis_alignment(CrossAxisAlignment::Center)
                                        .children(move || {
                                            let img = st.with(|v| v.mouse_img.clone());
                                            if let Some(im) = img {
                                                image().painter(im).modifier(
                                                    Modifier::new()
                                                        .width(Dp(150.0))
                                                        .height(Dp(278.0)),
                                                );
                                            }
                                            row()
                                                .modifier(Modifier::new())
                                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                                .children(move || {
                                                    let s = st.with(|v| v.s.clone());
                                                    text("主色".to_string()).size(Dp(13.0));
                                                    text(" ●".to_string())
                                                        .size(Dp(20.0))
                                                        .color(rgb(s.led_color));
                                                    spacer()
                                                        .modifier(Modifier::new().width(Dp(14.0)));
                                                    text("副色".to_string()).size(Dp(13.0));
                                                    text(" ●".to_string())
                                                        .size(Dp(20.0))
                                                        .color(rgb(s.led_secondary));
                                                });
                                        });
                                });
                        });
                });
        });
}

fn color_block(st: State<UiState>, title: &'static str, which: usize, c: [u8; 3]) {
    row()
        .modifier(Modifier::new().fill_max_width())
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            text("●".to_string()).size(Dp(18.0)).color(rgb(c));
            text(format!(" {}  {}", title, hex(c))).size(Dp(14.0));
            spacer().modifier(Modifier::new().width(Dp(12.0)));
            for ch in 0..3usize {
                let st1 = st;
                let cur = c[ch];
                let label = CHANNEL_LABELS[ch];
                column()
                    .modifier(Modifier::new().weight(1.0))
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .children(move || {
                        text(format!("{} {}", label, cur)).size(Dp(12.0));
                        slider(cur as f32 / 255.0)
                            .size(SliderSize::Small)
                            .modifier(Modifier::new().fill_max_width())
                            .on_change(move |x| {
                                let v = (x.clamp(0.0, 1.0) * 255.0).round() as u8;
                                edit_setting(st1, SettingItem::Led, move |s| {
                                    let target = if which == 0 {
                                        &mut s.led_color
                                    } else {
                                        &mut s.led_secondary
                                    };
                                    if target[ch] != v {
                                        target[ch] = v;
                                    }
                                });
                            });
                    });
            }
        });
}
