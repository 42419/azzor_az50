//! Advanced page: polling rate, debounce, LOD, algorithm switches, device info.

use tessera_components::alignment::CrossAxisAlignment;
use tessera_components::column::column;
use tessera_components::flow_row::flow_row;
use tessera_components::md3::button::button;
use tessera_components::md3::chip::chip;
use tessera_components::md3::modifier::ModifierExt as _;
use tessera_components::md3::scrollable::ScrollableController;
use tessera_components::md3::slider::{slider, SliderSize};
use tessera_components::md3::switch::switch;
use tessera_components::md3::text::text;
use tessera_components::row::row;
use tessera_components::spacer::spacer;
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{remember, Dp, Modifier, State};

use super::state::*;
use super::theme::{self, ThemeMode, PALETTES};
use super::widgets::{kv_row, section};
use crate::model::*;

const SLEEP_CHOICES: [u8; 5] = [1, 3, 5, 10, 20];

fn switch_row(st: State<UiState>, index: usize, name: &'static str, desc: &'static str, on: bool) {
    row()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(Dp(0.0), Dp(6.0)),
        )
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            column()
                .modifier(Modifier::new().weight(1.0))
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .children(move || {
                    text(name.to_string()).size(Dp(14.0));
                    text(desc.to_string()).size(Dp(12.0));
                });
            switch(on).on_toggle(move |v| {
                let item = match index {
                    0 => SettingItem::Ripple,
                    1 => SettingItem::AngleSnap,
                    2 => SettingItem::MotionSync,
                    3 => SettingItem::Efficiency,
                    4 => SettingItem::Sleep,
                    _ => SettingItem::Wakeup,
                };
                edit_setting(st, item, move |s| match index {
                    0 => s.ripple = v,
                    1 => s.angle_snap = v,
                    2 => s.motion_sync = v,
                    3 => s.efficiency = v,
                    4 => s.light_off_move = v,
                    _ => s.wakeup = v,
                });
            });
        });
}

pub fn page_advanced(st: State<UiState>) {
    let s = st.with(|v| v.s.clone());
    let dev = st.with(|v| v.dev.clone());
    let log_open = st.with(|v| v.log_open);
    let logs = st.with(|v| v.log.clone());

    column()
        .modifier(Modifier::new().fill_max_size())
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .children(move || {
            let dev = dev.clone();
            let logs = logs.clone();
            let scroll = remember(ScrollableController::new);
            column()
                .modifier(Modifier::new().fill_max_width().weight(1.0).vertical_scroll(scroll))
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .children(move || {
                    let dev = dev.clone();
                    let logs = logs.clone();
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .children(move || {
                            let dev = dev.clone();
                            let logs = logs.clone();
                            // ---- left column -------------------------------------
                            column()
                                .modifier(Modifier::new().weight(1.0))
                                .cross_axis_alignment(CrossAxisAlignment::Start)
                                .children(move || {
                                    section()
                                        .title("回报率")
                                        .subtitle("USB 轮询频率，越高越跟手，也越耗电")
                                        .child(move || {
                                            row()
                                                .modifier(Modifier::new().fill_max_width())
                                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                                .children(move || {
                                                    for r in RATES {
                                                        let st1 = st;
                                                        chip()
                                                            .filter(format!("{} Hz", r))
                                                            .selected(s.rate == r)
                                                            .on_click(move || {
                                                                edit_setting(
                                                                    st1,
                                                                    SettingItem::Rate,
                                                                    move |s| {
                                                                        if s.rate != r {
                                                                            s.rate = r;
                                                                        }
                                                                    },
                                                                );
                                                            });
                                                    }
                                                });
                                            spacer().modifier(Modifier::new().height(Dp(8.0)));
                                            let rate = s.rate.max(125) as u32;
                                            let interval_x100 = (100_000 + rate / 2) / rate;
                                            text(format!(
                                                "当前回报间隔 {}.{:02} ms · 无线模式下高回报率更耗电",
                                                interval_x100 / 100,
                                                interval_x100 % 100
                                            ))
                                            .size(Dp(12.0));
                                        });
                                    spacer().modifier(Modifier::new().height(Dp(14.0)));
                                    section()
                                        .title("传感器")
                                        .subtitle("按键去抖与静默高度（LOD）")
                                        .child(move || {
                                            row()
                                                .modifier(Modifier::new().fill_max_width())
                                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                                .children(move || {
                                                    text("去抖时间".to_string()).size(Dp(14.0));
                                                    spacer().modifier(Modifier::new().width(Dp(14.0)));
                                                    let st2 = st;
                                                    slider((s.debounce.clamp(4, 20) as f32 - 4.0) / 16.0)
                                                        .size(SliderSize::Medium)
                                                        .steps(9)
                                                        .modifier(Modifier::new().weight(1.0))
                                                        .on_change(move |x| {
                                                            let v = 4
                                                                + ((x.clamp(0.0, 1.0) * 16.0) / 2.0)
                                                                    .round()
                                                                    as u8
                                                                    * 2;
                                                            let v = v.min(20);
                                                            edit_setting(
                                                                st2,
                                                                SettingItem::Debounce,
                                                                move |s| {
                                                                    if s.debounce != v {
                                                                        s.debounce = v;
                                                                    }
                                                                },
                                                            );
                                                        });
                                                    spacer().modifier(Modifier::new().width(Dp(12.0)));
                                                    text(format!("{} ms", s.debounce)).size(Dp(14.0));
                                                });
                                            spacer().modifier(Modifier::new().height(Dp(8.0)));
                                            row()
                                                .modifier(Modifier::new().fill_max_width())
                                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                                .children(move || {
                                                    text("静默高度".to_string()).size(Dp(14.0));
                                                    text("  抬起鼠标后停止追踪的高度".to_string())
                                                        .size(Dp(12.0));
                                                    spacer().modifier(Modifier::new().weight(1.0));
                                                    for l in 1u8..=2 {
                                                        let st3 = st;
                                                        chip()
                                                            .filter(format!("{} mm", l))
                                                            .selected(s.lod == l)
                                                            .on_click(move || {
                                                                edit_setting(
                                                                    st3,
                                                                    SettingItem::Lod,
                                                                    move |s| {
                                                                        if s.lod != l {
                                                                            s.lod = l;
                                                                        }
                                                                    },
                                                                );
                                                            });
                                                    }
                                                });
                                        });
                                    spacer().modifier(Modifier::new().height(Dp(14.0)));
                                    section()
                                        .title("电源与唤醒")
                                        .subtitle("休眠定时、关灯与唤醒方式")
                                        .child(move || {
                                            row()
                                                .modifier(Modifier::new().fill_max_width())
                                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                                .children(move || {
                                                    text("休眠时间".to_string()).size(Dp(14.0));
                                                    spacer().modifier(Modifier::new().width(Dp(14.0)));
                                                    for m in SLEEP_CHOICES {
                                                        let st4 = st;
                                                        chip()
                                                            .filter(format!("{} 分", m))
                                                            .selected(s.sleep_min == m)
                                                            .on_click(move || {
                                                                edit_setting(
                                                                    st4,
                                                                    SettingItem::Sleep,
                                                                    move |s| {
                                                                        if s.sleep_min != m {
                                                                            s.sleep_min = m;
                                                                        }
                                                                    },
                                                                );
                                                            });
                                                    }
                                                });
                                            spacer().modifier(Modifier::new().height(Dp(4.0)));
                                            switch_row(
                                                st,
                                                4,
                                                "移动时关闭灯光",
                                                "检测到移动时暂时熄灭灯效，省电",
                                                s.light_off_move,
                                            );
                                            switch_row(
                                                st,
                                                5,
                                                "移动唤醒",
                                                "休眠后移动鼠标自动唤醒",
                                                s.wakeup,
                                            );
                                        });
                                });
                            spacer().modifier(Modifier::new().width(Dp(14.0)));
                            // ---- right column ------------------------------------
                            column()
                                .modifier(Modifier::new().weight(1.0))
                                .cross_axis_alignment(CrossAxisAlignment::Start)
                                .children(move || {
                                    let dev = dev.clone();
                                    let logs = logs.clone();
                                    section()
                                        .title("外观与主题")
                                        .subtitle("明暗模式可跟随系统或手动指定，并内置 6 套配色预设")
                                        .child(move || {
                                            let prefs_now = st.with(|v| v.prefs);
                                            let dark_now = st.with(|v| v.is_dark());
                                            text("明暗模式".to_string()).size(Dp(13.0));
                                            spacer().modifier(Modifier::new().height(Dp(6.0)));
                                            flow_row()
                                                .modifier(Modifier::new().fill_max_width())
                                                .item_spacing(Dp(6.0))
                                                .line_spacing(Dp(4.0))
                                                .children(move || {
                                                    for mode in ThemeMode::ALL {
                                                        let st_mode = st;
                                                        chip()
                                                            .filter(mode.label())
                                                            .selected(prefs_now.mode == mode)
                                                            .on_click(move || set_theme_mode(st_mode, mode));
                                                    }
                                                });
                                            spacer().modifier(Modifier::new().height(Dp(6.0)));
                                            let state_line = match prefs_now.mode {
                                                ThemeMode::System => format!(
                                                    "正在跟随系统 · 当前为{}",
                                                    if dark_now { "深色" } else { "浅色" }
                                                ),
                                                _ => format!(
                                                    "已手动指定为{}（不再随系统切换）",
                                                    prefs_now.mode.label()
                                                ),
                                            };
                                            text(state_line).size(Dp(12.0));
                                            spacer().modifier(Modifier::new().height(Dp(10.0)));
                                            text(format!(
                                                "配色预设 · 当前 {}",
                                                PALETTES[prefs_now.palette_index()].name
                                            ))
                                            .size(Dp(13.0));
                                            spacer().modifier(Modifier::new().height(Dp(6.0)));
                                            flow_row()
                                                .modifier(Modifier::new().fill_max_width())
                                                .item_spacing(Dp(6.0))
                                                .line_spacing(Dp(4.0))
                                                .max_items_per_line(3)
                                                .children(move || {
                                                    for (i, preset) in PALETTES.iter().enumerate() {
                                                        let st_preset = st;
                                                        let picked =
                                                            prefs_now.palette_index() == i;
                                                        chip()
                                                            .filter(preset.name)
                                                            .leading_icon(theme::swatch_image(preset.seed))
                                                            .selected(picked)
                                                            .on_click(move || set_palette(st_preset, i));
                                                    }
                                                });
                                        });
                                    spacer().modifier(Modifier::new().height(Dp(14.0)));
                                    section()
                                        .title("算法与省电")
                                        .subtitle("传感器算法开关")
                                        .child(move || {
                                            switch_row(st, 0, "涟漪控制", "抑制高速移动抖动", s.ripple);
                                            switch_row(st, 1, "直线修正", "自动修正水平垂直", s.angle_snap);
                                            switch_row(st, 2, "运动同步", "传感器与回报率同步", s.motion_sync);
                                            switch_row(st, 3, "省电模式", "降低功耗的轮询策略", s.efficiency);
                                        });
                                    spacer().modifier(Modifier::new().height(Dp(14.0)));
                                    section()
                                        .title("设备与固件")
                                        .subtitle("连接后每 2 秒自动读取 0x30 状态报告，刷新下列可读数值")
                                        .child(move || {
                                            let dev = dev.clone();
                                            let logs = logs.clone();
                                            let pid = if dev.wired { PID_WIRED } else { PID_WIRELESS };
                                            let firmware = if dev.connected {
                                                format!("v{}.{}", dev.fw >> 8, dev.fw & 0xFF)
                                            } else {
                                                "—".to_string()
                                            };
                                            let identify = if dev.identify.is_empty() {
                                                "—".to_string()
                                            } else {
                                                dev.identify.clone()
                                            };
                                            let transport = if dev.transport.is_empty() {
                                                "—".to_string()
                                            } else {
                                                dev.transport.clone()
                                            };
                                            kv_row().label("设备").value("AZZOR AZ50 无线鼠标");
                                            kv_row().label("VID / PID").value(format!("088D / {:04X}", pid));
                                            kv_row().label("固件").value(firmware);
                                            kv_row().label("标识").value(identify);
                                            kv_row().label("通道").value(transport);
                                            kv_row()
                                                .label("传感器")
                                                .value(dev.sensor_label());
                                            kv_row()
                                                .label("传感器代码")
                                                .value(if dev.connected {
                                                    format!("0x{:02X}", dev.sensor_code)
                                                } else {
                                                    "—".to_string()
                                                });
                                            kv_row()
                                                .label("当前 DPI 档位")
                                                .value(match dev.active_stage {
                                                    Some(i) if dev.connected => {
                                                        format!("第 {} 档", i + 1)
                                                    }
                                                    _ => "—".to_string(),
                                                });
                                            kv_row()
                                                .label("DPI 档位数")
                                                .value(match dev.stage_count {
                                                    Some(n) if dev.connected => {
                                                        format!("{} 档", n)
                                                    }
                                                    _ => "—".to_string(),
                                                });
                                            kv_row().label("电量").value(if dev.connected {
                                                format!(
                                                    "{}%{}",
                                                    dev.battery,
                                                    if dev.charging { " · 充电中" } else { "" }
                                                )
                                            } else {
                                                "—".to_string()
                                            });
                                            kv_row().label("在线状态").value(if dev.connected {
                                                if dev.online {
                                                    "在线".to_string()
                                                } else {
                                                    "离线 / 休眠".to_string()
                                                }
                                            } else {
                                                "—".to_string()
                                            });
                                            spacer().modifier(Modifier::new().height(Dp(8.0)));
                                            let st5 = st;
                                            button()
                                                .tonal()
                                                .on_click(move || {
                                                    st5.with_mut(|u| u.log_open = !u.log_open)
                                                })
                                                .child(move || {
                                                    text(
                                                        if log_open { "收起通信日志" } else { "查看通信日志" }
                                                            .to_string(),
                                                    )
                                                    .size(Dp(14.0));
                                                });
                                            if log_open {
                                                spacer().modifier(Modifier::new().height(Dp(8.0)));
                                                if logs.is_empty() {
                                                    text("暂无通信记录".to_string()).size(Dp(12.0));
                                                }
                                                for line in logs.iter().rev().take(10) {
                                                    text(line.clone()).size(Dp(12.0));
                                                }
                                            }
                                        });
                                });
                        });
                });
        });
}
