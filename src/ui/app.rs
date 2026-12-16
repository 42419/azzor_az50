//! Application shell: Material 3 Expressive navigation drawer + content area.

use tessera_components::alignment::{CrossAxisAlignment, MainAxisAlignment};
use tessera_components::column::column;
use tessera_components::md3::button::button;
use tessera_components::md3::card::{card, CardVariant};
use tessera_components::md3::icon::icon;
use tessera_components::md3::icon_button::icon_button;
use tessera_components::md3::material_icons::filled;
use tessera_components::md3::navigation_drawer::{navigation_drawer, navigation_drawer_item};
use tessera_components::md3::surface::surface;
use tessera_components::md3::text::text;
use tessera_components::md3::theme::material_theme;
use tessera_components::row::row;
use tessera_components::spacer::spacer;
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{remember, tessera, Color, Dp, Modifier, State};

use super::page_advanced::page_advanced;
use super::page_buttons::page_buttons;
use super::page_device::page_device;
use super::page_dpi::page_dpi;
use super::page_lighting::page_lighting;
use super::page_macros::page_macros;
use super::state::*;
use super::theme;

fn nav_icon_svg(page: Page) -> tessera_components::painter::Painter {
    match page {
        Page::Device => filled::MOUSE_SVG.into(),
        Page::Dpi => filled::SPEED_SVG.into(),
        Page::Lighting => filled::LIGHTBULB_SVG.into(),
        Page::Buttons => filled::KEYBOARD_SVG.into(),
        Page::Macros => filled::GAMEPAD_SVG.into(),
        Page::Advanced => filled::TUNE_SVG.into(),
    }
}

fn sidebar(st: State<UiState>, rt: State<Runtime>) {
    let page = st.with(|v| v.page);
    let dev = st.with(|v| v.dev.clone());
    let dark = st.with(|v| v.is_dark());
    let ok_dot = if dark {
        Color::from_rgb_u8(94, 214, 132)
    } else {
        Color::from_rgb_u8(22, 128, 68)
    };
    let err_dot = if dark {
        Color::from_rgb_u8(238, 108, 108)
    } else {
        Color::from_rgb_u8(190, 45, 45)
    };
    navigation_drawer()
        .modifier(Modifier::new().width(Dp(236.0)).fill_max_height())
        .accessibility_label("主导航")
        .content(move || {
            let dev = dev.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .children(move || {
                    let dev = dev.clone();
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .padding_symmetric(Dp(10.0), Dp(4.0)),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(|| {
                            text("AZZOR".to_string()).size(Dp(26.0));
                            spacer().modifier(Modifier::new().width(Dp(8.0)));
                            text("AZ50".to_string()).size(Dp(15.0));
                        });
                    text("无线游戏鼠标 · 配置工具".to_string()).size(Dp(12.0));
                    spacer().modifier(Modifier::new().height(Dp(18.0)));
                    for (p, title, _, _) in NAV {
                        let st1 = st;
                        navigation_drawer_item()
                            .label(title.to_string())
                            .selected(page == p)
                            .icon(move || {
                                icon().painter(nav_icon_svg(p)).size(Dp(20.0));
                            })
                            .on_click(move || st1.with_mut(|u| u.page = p));
                    }
                    spacer().modifier(Modifier::new().weight(1.0));
                    card()
                        .variant(CardVariant::Outlined)
                        .modifier(Modifier::new().fill_max_width())
                        .content(move || {
                            let dev = dev.clone();
                            column()
                                .modifier(Modifier::new().fill_max_width().padding_all(Dp(14.0)))
                                .cross_axis_alignment(CrossAxisAlignment::Start)
                                .children(move || {
                                    let dev = dev.clone();
                                    row()
                                        .modifier(Modifier::new())
                                        .cross_axis_alignment(CrossAxisAlignment::Center)
                                        .children(move || {
                                            text("●".to_string()).size(Dp(16.0)).color(
                                                if dev.connected { ok_dot } else { err_dot },
                                            );
                                            text(
                                                if dev.connected {
                                                    " 已连接"
                                                } else {
                                                    " 未连接"
                                                }
                                                .to_string(),
                                            )
                                            .size(Dp(14.0));
                                        });
                                    let sub = if dev.connected {
                                        if dev.wired {
                                            "USB 有线"
                                        } else {
                                            "2.4G 无线"
                                        }
                                        .to_string()
                                    } else if dev.error.is_empty() {
                                        "正在等待设备…".to_string()
                                    } else {
                                        dev.error.clone()
                                    };
                                    text(sub).size(Dp(12.0));
                                    if dev.connected {
                                        text(format!(
                                            "电量 {}%{}",
                                            dev.battery,
                                            if dev.charging { " · 充电中" } else { "" }
                                        ))
                                        .size(Dp(12.0));
                                    }
                                    let st2 = st;
                                    let rt2 = rt;
                                    let connected = dev.connected;
                                    button()
                                        .tonal()
                                        .on_click(move || {
                                            if connected {
                                                refresh(st2, rt2)
                                            } else {
                                                connect(st2, rt2)
                                            }
                                        })
                                        .child(move || {
                                            text(
                                                if connected {
                                                    "立即刷新"
                                                } else {
                                                    "连接设备"
                                                }
                                                .to_string(),
                                            )
                                            .size(Dp(13.0));
                                        });
                                });
                        });
                });
        });
}

fn reset_confirm(st: State<UiState>, rt: State<Runtime>) {
    column()
        .modifier(Modifier::new().fill_max_size())
        .main_axis_alignment(MainAxisAlignment::Center)
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            card()
                .variant(CardVariant::Elevated)
                .modifier(Modifier::new().width(Dp(440.0)))
                .content(move || {
                    column()
                        .modifier(Modifier::new().fill_max_width().padding_all(Dp(24.0)))
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .children(move || {
                            text("恢复默认设置？".to_string()).size(Dp(22.0));
                            spacer().modifier(Modifier::new().height(Dp(8.0)));
                            text("本机配置将恢复为出厂值，并可同步写入鼠标。".to_string())
                                .size(Dp(14.0));
                            spacer().modifier(Modifier::new().height(Dp(18.0)));
                            row().modifier(Modifier::new()).children(move || {
                                let st1 = st;
                                button()
                                    .text()
                                    .on_click(move || st1.with_mut(|u| u.confirm_reset = false))
                                    .child(|| text("取消".to_string()).size(Dp(14.0)));
                                spacer().modifier(Modifier::new().width(Dp(10.0)));
                                let st2 = st;
                                let rt2 = rt;
                                button()
                                    .filled()
                                    .on_click(move || reset_defaults(st2, rt2))
                                    .child(|| text("确认恢复".to_string()).size(Dp(14.0)));
                            });
                        });
                });
        });
}

fn main_area(st: State<UiState>, rt: State<Runtime>) {
    let page = st.with(|v| v.page);
    let confirming = st.with(|v| v.confirm_reset);
    let status = st.with(|v| {
        if !v.toast.is_empty() {
            v.toast.clone()
        } else if !v.in_flight.is_empty() {
            "正在写入设备…".to_string()
        } else if !v.pending.is_empty() {
            "等待自动应用…".to_string()
        } else if v.dev.connected {
            "修改后 1 秒自动生效".to_string()
        } else {
            "修改将保存到本机，连接后下发".to_string()
        }
    });
    let dark = st.with(|v| v.is_dark());
    let (title, sub) = page.title_sub();

    column()
        .modifier(Modifier::new().weight(1.0).fill_max_height())
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .children(move || {
            let status = status.clone();
            row()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .padding_symmetric(Dp(28.0), Dp(18.0)),
                )
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    let status = status.clone();
                    column()
                        .modifier(Modifier::new().weight(1.0))
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .children(move || {
                            text(title.to_string()).size(Dp(30.0));
                            text(sub.to_string()).size(Dp(13.0));
                        });
                    text(status.clone()).size(Dp(13.0));
                    spacer().modifier(Modifier::new().width(Dp(14.0)));
                    let st_theme = st;
                    icon_button()
                        .filled_tonal()
                        .icon(if dark {
                            filled::LIGHT_MODE_SVG
                        } else {
                            filled::DARK_MODE_SVG
                        })
                        .accessibility_label(if dark {
                            "切换到浅色主题"
                        } else {
                            "切换到深色主题"
                        })
                        .on_click(move || toggle_theme(st_theme));
                    spacer().modifier(Modifier::new().width(Dp(6.0)));
                    let st_palette = st;
                    icon_button()
                        .filled_tonal()
                        .icon(filled::PALETTE_SVG)
                        .accessibility_label("切换主题配色")
                        .on_click(move || cycle_palette(st_palette));
                    spacer().modifier(Modifier::new().width(Dp(12.0)));
                    let st1 = st;
                    button()
                        .tonal()
                        .on_click(move || save_local(st1))
                        .child(|| text("保存配置".to_string()).size(Dp(14.0)));
                });
            column()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .weight(1.0)
                        .padding_symmetric(Dp(28.0), Dp(4.0)),
                )
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .children(move || {
                    if confirming {
                        reset_confirm(st, rt);
                    } else {
                        match page {
                            Page::Device => page_device(st, rt),
                            Page::Dpi => page_dpi(st),
                            Page::Lighting => page_lighting(st),
                            Page::Buttons => page_buttons(st),
                            Page::Macros => page_macros(st, rt),
                            Page::Advanced => page_advanced(st),
                        }
                    }
                });
        });
}

#[tessera]
pub fn app() {
    let st = remember(UiState::new);
    let rt = remember(Runtime::new);
    let watcher = remember(|| theme::start_theme_watcher(st));
    watcher.with(|_| ());
    let status_loop = remember(|| start_status_loop(st, rt));
    status_loop.with(|_| ());
    // Subscribe the root to appearance changes and resolve the theme inside
    // the callback: Tessera keeps callback handles stable across rebuilds, so
    // the callback must read live state instead of capturing a snapshot.
    let _ = st.with(|v| (v.prefs, v.system_dark));
    material_theme()
        .theme(move || {
            let prefs = st.with(|v| v.prefs);
            let system_dark = st.with(|v| v.system_dark);
            theme::build_theme(prefs, system_dark)
        })
        .child(move || {
            surface()
                .modifier(Modifier::new().fill_max_size())
                .child(move || {
                    row()
                        .modifier(Modifier::new().fill_max_size())
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .children(move || {
                            sidebar(st, rt);
                            main_area(st, rt);
                        });
                });
        });
}
