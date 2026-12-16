//! Sensitivity page: five DPI stages, stage count and indicator colours.

use tessera_components::alignment::{CrossAxisAlignment, MainAxisAlignment};
use tessera_components::column::column;
use tessera_components::md3::button::button;
use tessera_components::md3::chip::chip;
use tessera_components::md3::modifier::ModifierExt as _;
use tessera_components::md3::scrollable::ScrollableController;
use tessera_components::md3::slider::{slider, SliderSize};
use tessera_components::md3::text::text;
use tessera_components::row::row;
use tessera_components::spacer::spacer;
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{remember, Color, Dp, Modifier, State};

use super::state::*;
use super::theme::{contrast_on, rgb};
use super::widgets::section;
use crate::model::{dpi_round, SettingItem, DPI_MAX, DPI_MIN};
use crate::util::{hex, CHANNEL_LABELS};

fn to_frac(v: u16) -> f32 {
    let lo = DPI_MIN as f32;
    let hi = DPI_MAX as f32;
    ((v as f32).clamp(lo, hi) - lo) / (hi - lo)
}

fn from_frac(x: f32) -> u16 {
    let lo = DPI_MIN as f32;
    let hi = DPI_MAX as f32;
    let raw = lo + x.clamp(0.0, 1.0) * (hi - lo);
    dpi_round(raw.round() as u16)
}

pub fn page_dpi(st: State<UiState>) {
    let s = st.with(|v| v.s.clone());
    let sel_color = st.with(|v| v.sel_dpi_color).min(4);
    let dark = st.with(|v| v.is_dark());
    let disabled_dot = if dark {
        Color::from_rgb_u8(90, 96, 110)
    } else {
        Color::from_rgb_u8(176, 181, 192)
    };

    let scroll = remember(ScrollableController::new);
    column()
        .modifier(Modifier::new().fill_max_size())
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .children(move || {
            column()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .weight(1.0)
                        .vertical_scroll(scroll),
                )
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .children(move || {
                    section()
                        .title("DPI 档位")
                        .subtitle("每一档可单独设定数值与指示颜色，滚轮下方的 DPI 键用于循环切换")
                        .child(move || {
                            for i in 0..5usize {
                                let stage = s.dpi[i];
                                let col = rgb(s.dpi_colors[i]);
                                let enabled = i < s.dpi_count as usize;
                                let active = s.dpi_active as usize == i && enabled;
                                let st1 = st;
                                let st2 = st;
                                row()
                                    .modifier(
                                        Modifier::new()
                                            .fill_max_width()
                                            .padding_symmetric(Dp(0.0), Dp(6.0)),
                                    )
                                    .cross_axis_alignment(CrossAxisAlignment::Center)
                                    .children(move || {
                                        text("●".to_string()).size(Dp(20.0)).color(if enabled {
                                            col
                                        } else {
                                            disabled_dot
                                        });
                                        spacer().modifier(Modifier::new().width(Dp(8.0)));
                                        text(format!("档位 {}", i + 1)).size(Dp(14.0));
                                        spacer().modifier(Modifier::new().width(Dp(14.0)));
                                        let frac = to_frac(stage);
                                        slider(frac)
                                            .size(SliderSize::Medium)
                                            .disabled(!enabled)
                                            .modifier(Modifier::new().weight(1.0))
                                            .on_change(move |x| {
                                                let v = from_frac(x);
                                                edit_setting(st1, SettingItem::Dpi, move |s| {
                                                    if s.dpi[i] != v {
                                                        s.dpi[i] = v;
                                                    }
                                                });
                                            });
                                        spacer().modifier(Modifier::new().width(Dp(14.0)));
                                        text(format!("{}", stage)).size(Dp(20.0));
                                        text(" DPI".to_string()).size(Dp(12.0));
                                        spacer().modifier(Modifier::new().width(Dp(14.0)));
                                        chip()
                                            .filter(if active {
                                                "当前档位"
                                            } else {
                                                "设为当前"
                                            })
                                            .selected(active)
                                            .enabled(enabled)
                                            .on_click(move || {
                                                edit_setting(st2, SettingItem::Dpi, move |s| {
                                                    if s.dpi_active != i as u8 {
                                                        s.dpi_active = i as u8;
                                                    }
                                                });
                                            });
                                    });
                            }
                            spacer().modifier(Modifier::new().height(Dp(8.0)));
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    text("启用的档位数".to_string()).size(Dp(14.0));
                                    spacer().modifier(Modifier::new().width(Dp(16.0)));
                                    for n in 1..=5u8 {
                                        let st4 = st;
                                        chip()
                                            .filter(format!("{}", n))
                                            .selected(s.dpi_count == n)
                                            .on_click(move || {
                                                edit_setting(st4, SettingItem::Dpi, move |s| {
                                                    if s.dpi_count != n {
                                                        s.dpi_count = n;
                                                        if s.dpi_active >= n {
                                                            s.dpi_active = n - 1;
                                                        }
                                                    }
                                                });
                                            });
                                    }
                                });
                        });
                    spacer().modifier(Modifier::new().height(Dp(16.0)));
                    section()
                        .title("档位指示色")
                        .subtitle("选择档位后调整该档的灯光颜色")
                        .child(move || {
                            let c = s.dpi_colors[sel_color];
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    for (i, col) in s.dpi_colors.iter().enumerate() {
                                        let st4 = st;
                                        let col = *col;
                                        button()
                                            .filled()
                                            .selected(i == sel_color)
                                            .color(rgb(col))
                                            .content_color(contrast_on(col))
                                            .on_click(move || st4.with_mut(|u| u.sel_dpi_color = i))
                                            .child(move || {
                                                text(hex(col)).size(Dp(13.0));
                                            });
                                        spacer().modifier(Modifier::new().width(Dp(8.0)));
                                    }
                                });
                            spacer().modifier(Modifier::new().height(Dp(12.0)));
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    text(format!("当前颜色 {}", hex(c))).size(Dp(14.0));
                                    spacer().modifier(Modifier::new().width(Dp(16.0)));
                                    text("切换档位时点亮对应颜色".to_string()).size(Dp(13.0));
                                });
                            for ch in 0..3usize {
                                let st6 = st;
                                let cur = c[ch];
                                let name = CHANNEL_LABELS[ch];
                                row()
                                    .modifier(Modifier::new().fill_max_width())
                                    .main_axis_alignment(MainAxisAlignment::Center)
                                    .cross_axis_alignment(CrossAxisAlignment::Center)
                                    .children(move || {
                                        text(name.to_string()).size(Dp(13.0));
                                        spacer().modifier(Modifier::new().width(Dp(10.0)));
                                        slider(cur as f32 / 255.0)
                                            .size(SliderSize::Small)
                                            .modifier(Modifier::new().weight(1.0))
                                            .on_change(move |x| {
                                                let v = (x.clamp(0.0, 1.0) * 255.0).round() as u8;
                                                edit_setting(
                                                    st6,
                                                    SettingItem::DpiColors,
                                                    move |s| {
                                                        if s.dpi_colors[sel_color][ch] != v {
                                                            s.dpi_colors[sel_color][ch] = v;
                                                        }
                                                    },
                                                );
                                            });
                                        spacer().modifier(Modifier::new().width(Dp(10.0)));
                                        text(format!("{:>3}", cur)).size(Dp(13.0));
                                    });
                            }
                        });
                });
        });
}
