//! Button assignment page: key selector, mouse preview and function catalogue.

use tessera_components::alignment::{CrossAxisAlignment, MainAxisAlignment};
use tessera_components::column::column;
use tessera_components::flow_row::flow_row;
use tessera_components::image::image;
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

pub fn page_buttons(st: State<UiState>) {
    let sel = st.with(|v| v.sel_key).min(5);

    column()
        .modifier(Modifier::new().fill_max_size())
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .children(move || {
            row()
                .modifier(Modifier::new().fill_max_size())
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .children(move || {
                    column()
                        .modifier(Modifier::new().width(Dp(292.0)))
                        .children(move || {
                            section()
                                .title("选择按键")
                                .subtitle("点击按键名称后进行功能设置")
                                .child(move || {
                                    let img = st.with(|v| v.mouse_img.clone());
                                    column()
                                        .modifier(Modifier::new().width(Dp(250.0)))
                                        .main_axis_alignment(MainAxisAlignment::Center)
                                        .cross_axis_alignment(CrossAxisAlignment::Center)
                                        .children(move || {
                                            let img = img.clone();
                                            if let Some(im) = img {
                                                image().painter(im).modifier(
                                                    Modifier::new()
                                                        .width(Dp(132.0))
                                                        .height(Dp(244.0)),
                                                );
                                            }
                                            spacer().modifier(Modifier::new().height(Dp(8.0)));
                                            for (i, name) in KEY_NAMES.iter().enumerate() {
                                                let st1 = st;
                                                chip().filter(*name).selected(sel == i).on_click(
                                                    move || st1.with_mut(|u| u.sel_key = i),
                                                );
                                            }
                                        });
                                });
                        });
                    spacer().modifier(Modifier::new().width(Dp(16.0)));
                    column()
                        .modifier(Modifier::new().weight(1.0))
                        .children(move || {
                            section()
                                .title(format!("{} · 按键 {}", KEY_NAMES[sel], sel + 1))
                                .subtitle(format!(
                                    "当前功能：{}  —  在下方列表中选择新的功能",
                                    fn_label(
                                        st.with(|v| v.s.keys[sel]),
                                        &st.with(|v| v.s.macros.clone())
                                    )
                                ))
                                .child(move || {
                                    let s = st.with(|v| v.s.clone());
                                    let scroll = remember(ScrollableController::new);
                                    column()
                                        .modifier(
                                            Modifier::new()
                                                .fill_max_width()
                                                .height(Dp(470.0))
                                                .vertical_scroll(scroll),
                                        )
                                        .cross_axis_alignment(CrossAxisAlignment::Start)
                                        .children(move || {
                                            let s = s.clone();
                                            let groups = [
                                                G_MOUSE, G_DPI, G_MEDIA, G_ADV, G_MACRO, G_DISABLE,
                                            ];
                                            for g in groups {
                                                text(group_name(g).to_string()).size(Dp(13.0));
                                                spacer().modifier(Modifier::new().height(Dp(4.0)));
                                                let key = s.keys[sel];
                                                let group_macros = s.macros.clone();
                                                flow_row()
                                                    .modifier(Modifier::new().fill_max_width())
                                                    .item_spacing(Dp(6.0))
                                                    .line_spacing(Dp(2.0))
                                                    .children(move || {
                                                        if g == G_MACRO {
                                                            for m in group_macros.iter() {
                                                                let st1 = st;
                                                                let id = macro_fn(m.id);
                                                                chip()
                                                                    .filter(format!(
                                                                        "宏 · {}",
                                                                        m.name
                                                                    ))
                                                                    .selected(key == id)
                                                                    .on_click(move || {
                                                                        edit_setting(
                                                                            st1,
                                                                            SettingItem::Key(
                                                                                sel as u8,
                                                                            ),
                                                                            move |s| {
                                                                                if s.keys[sel] != id
                                                                                {
                                                                                    s.keys[sel] =
                                                                                        id;
                                                                                }
                                                                            },
                                                                        );
                                                                    });
                                                            }
                                                            return;
                                                        }
                                                        for f in
                                                            FN_TABLE.iter().filter(|f| f.group == g)
                                                        {
                                                            let st1 = st;
                                                            let id = f.id;
                                                            chip()
                                                                .filter(f.name)
                                                                .selected(key == id)
                                                                .on_click(move || {
                                                                    edit_setting(
                                                                        st1,
                                                                        SettingItem::Key(sel as u8),
                                                                        move |s| {
                                                                            if s.keys[sel] != id {
                                                                                s.keys[sel] = id;
                                                                            }
                                                                        },
                                                                    );
                                                                });
                                                        }
                                                    });
                                                spacer().modifier(Modifier::new().height(Dp(8.0)));
                                            }
                                        });
                                });
                        });
                });
        });
}
