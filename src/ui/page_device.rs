//! Device overview page: mouse preview, live status tiles, config summary.

use tessera_components::alignment::{CrossAxisAlignment, MainAxisAlignment};
use tessera_components::column::column;
use tessera_components::image::image;
use tessera_components::md3::button::button;
use tessera_components::md3::card::{card, CardVariant};
use tessera_components::md3::text::text;
use tessera_components::row::row;
use tessera_components::spacer::spacer;
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Dp, Modifier, State};

use super::state::*;
use super::widgets::{kv_row, section};
use crate::model::*;

fn stat_card(label: String, value: String, sub: String) {
    card()
        .variant(CardVariant::Filled)
        .modifier(Modifier::new().weight(1.0))
        .content(move || {
            let label = label.clone();
            let value = value.clone();
            let sub = sub.clone();
            column()
                .modifier(Modifier::new().fill_max_width().padding_all(Dp(18.0)))
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .children(move || {
                    let label = label.clone();
                    let value = value.clone();
                    let sub = sub.clone();
                    text(label.clone()).size(Dp(12.0));
                    text(value.clone()).size(Dp(24.0));
                    text(sub.clone()).size(Dp(12.0));
                });
        });
}

pub fn page_device(st: State<UiState>, rt: State<Runtime>) {
    let s = st.with(|v| v.s.clone());
    let dev = st.with(|v| v.dev.clone());
    let img = st.with(|v| v.mouse_img.clone());
    let logs = st.with(|v| v.log.clone());
    let log_open = st.with(|v| v.log_open);

    column()
        .modifier(Modifier::new().fill_max_size())
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .children(move || {
            let dev = dev.clone();
            let img = img.clone();
            let logs = logs.clone();
            row()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .children(move || {
                    let img = img.clone();
                    let dev = dev.clone();
                    let logs = logs.clone();
                    card()
                        .variant(CardVariant::Filled)
                        .modifier(Modifier::new().width(Dp(280.0)))
                        .content(move || {
                            let img = img.clone();
                            column()
                                .modifier(Modifier::new().fill_max_width().padding_all(Dp(16.0)))
                                .main_axis_alignment(MainAxisAlignment::Center)
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    let img = img.clone();
                                    if let Some(im) = img.clone() {
                                        image().painter(im).modifier(
                                            Modifier::new().width(Dp(140.0)).height(Dp(259.0)),
                                        );
                                    }
                                    text("AZZOR AZ50 无线游戏鼠标".to_string()).size(Dp(14.0));
                                });
                        });
                    spacer().modifier(Modifier::new().width(Dp(16.0)));
                    column()
                        .modifier(Modifier::new().weight(1.0))
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .children(move || {
                            let dev = dev.clone();
                            let logs = logs.clone();
                            let battery = if dev.connected {
                                format!("{}%", dev.battery)
                            } else {
                                "—".to_string()
                            };
                            let power = if !dev.connected {
                                "未读取".to_string()
                            } else if dev.charging {
                                "充电中".to_string()
                            } else {
                                "电池供电".to_string()
                            };
                            let connection = if dev.connected {
                                let channel = if dev.wired {
                                    "USB 有线"
                                } else {
                                    "2.4G 无线"
                                };
                                if dev.online {
                                    channel.to_string()
                                } else {
                                    format!("{} · 离线", channel)
                                }
                            } else {
                                "—".to_string()
                            };
                            let polling = if dev.connected {
                                format!("轮询 {} Hz", s.rate)
                            } else {
                                "—".to_string()
                            };
                            let firmware = if dev.connected {
                                format!("v{}.{}", dev.fw >> 8, dev.fw & 0xFF)
                            } else {
                                "—".to_string()
                            };
                            let dpi_now = s.dpi[s.dpi_active.min(4) as usize];
                            let st2 = st;
                            let rt2 = rt;
                            let dev2_connected = dev.connected;
                            let sensor_text = format!("AZ50 / 传感器 {}", dev.sensor_label());
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .children(move || {
                                    stat_card("电量".into(), battery.clone(), power.clone());
                                    spacer().modifier(Modifier::new().width(Dp(12.0)));
                                    stat_card("连接".into(), connection.clone(), polling.clone());
                                });
                            spacer().modifier(Modifier::new().height(Dp(12.0)));
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .children(move || {
                                    stat_card("固件".into(), firmware.clone(), sensor_text.clone());
                                    spacer().modifier(Modifier::new().width(Dp(12.0)));
                                    stat_card(
                                        "当前 DPI".into(),
                                        format!("{}", dpi_now),
                                        format!("档位 {} / {}", s.dpi_active + 1, s.dpi_count),
                                    );
                                });
                            spacer().modifier(Modifier::new().height(Dp(12.0)));
                            section()
                                .title("当前配置")
                                .subtitle("修改任意项后 1 秒自动下发该项，并保存到本机")
                                .child(move || {
                                    let customized = s
                                        .keys
                                        .iter()
                                        .filter(|k| **k != FN_LEFT && **k != FN_RIGHT)
                                        .count();
                                    kv_row().label("DPI 档位").value(format!(
                                        "{} / 5 档 · 当前第 {} 档",
                                        s.dpi_count,
                                        s.dpi_active + 1
                                    ));
                                    kv_row().label("灯效").value(format!(
                                        "{} · 速度 {}",
                                        effect_name(s.led_effect),
                                        s.led_speed
                                    ));
                                    kv_row().label("回报率").value(format!("{} Hz", s.rate));
                                    kv_row()
                                        .label("去抖 / 静默高度")
                                        .value(format!("{} ms / {} mm", s.debounce, s.lod));
                                    kv_row()
                                        .label("自定义按键")
                                        .value(format!("{}/6", customized));
                                    spacer().modifier(Modifier::new().height(Dp(10.0)));
                                    row()
                                        .modifier(Modifier::new().fill_max_width())
                                        .cross_axis_alignment(CrossAxisAlignment::Center)
                                        .children(move || {
                                            button()
                                                .filled()
                                                .on_click(move || {
                                                    if dev2_connected {
                                                        refresh(st2, rt2)
                                                    } else {
                                                        connect(st2, rt2)
                                                    }
                                                })
                                                .child(move || {
                                                    let label = if dev2_connected {
                                                        "重新读取"
                                                    } else {
                                                        "连接设备"
                                                    };
                                                    text(label.to_string()).size(Dp(14.0));
                                                });
                                            spacer().modifier(Modifier::new().width(Dp(10.0)));
                                            button()
                                                .outlined()
                                                .on_click(move || {
                                                    st2.with_mut(|v| v.confirm_reset = true)
                                                })
                                                .child(|| {
                                                    text("恢复出厂".to_string()).size(Dp(14.0))
                                                });
                                            spacer().modifier(Modifier::new().width(Dp(10.0)));
                                            button()
                                                .text()
                                                .on_click(move || {
                                                    st2.with_mut(|v| v.log_open = !v.log_open)
                                                })
                                                .child(|| {
                                                    text("通信日志".to_string()).size(Dp(14.0))
                                                });
                                        });
                                });
                            if log_open {
                                spacer().modifier(Modifier::new().height(Dp(12.0)));
                                card()
                                    .variant(CardVariant::Outlined)
                                    .modifier(Modifier::new().fill_max_width())
                                    .content(move || {
                                        let logs = logs.clone();
                                        column()
                                            .modifier(
                                                Modifier::new()
                                                    .fill_max_width()
                                                    .padding_all(Dp(14.0)),
                                            )
                                            .cross_axis_alignment(CrossAxisAlignment::Start)
                                            .children(move || {
                                                let logs = logs.clone();
                                                if logs.is_empty() {
                                                    text("暂无通信记录".to_string()).size(Dp(12.0));
                                                }
                                                for line in logs.iter().rev().take(10) {
                                                    text(line.clone()).size(Dp(12.0));
                                                }
                                            });
                                    });
                            }
                        });
                });
        });
}
