//! Small reusable Material 3 Expressive building blocks.

use tessera_components::alignment::CrossAxisAlignment;
use tessera_components::column::column;
use tessera_components::image::ImageData;
use tessera_components::md3::card::{card, CardVariant};
use tessera_components::md3::text::text;
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{tessera, Dp, Modifier, RenderSlot};

/// A filled card with an optional title / subtitle and body content.
#[tessera]
pub fn section(
    #[prop(into)] title: Option<String>,
    #[prop(into)] subtitle: Option<String>,
    child: Option<RenderSlot>,
) {
    card()
        .variant(CardVariant::Filled)
        .modifier(Modifier::new().fill_max_width())
        .content(move || {
            let title = title.clone();
            let subtitle = subtitle.clone();
            column()
                .modifier(Modifier::new().fill_max_width().padding_all(Dp(20.0)))
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .children(move || {
                    if let Some(t) = title.clone() {
                        text(t).size(Dp(18.0));
                    }
                    if let Some(sub) = subtitle.clone() {
                        text(sub).size(Dp(13.0));
                    }
                    if let Some(c) = child {
                        c.render();
                    }
                });
        });
}

/// Page heading: large title with a muted subtitle.
#[tessera]
pub fn page_header(#[prop(into)] title: Option<String>, #[prop(into)] subtitle: Option<String>) {
    column()
        .modifier(Modifier::new().fill_max_width())
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .children(move || {
            if let Some(t) = title.clone() {
                text(t).size(Dp(28.0));
            }
            if let Some(s) = subtitle.clone() {
                text(s).size(Dp(13.0));
            }
        });
}

/// A compact label/value row used in summary cards.
#[tessera]
pub fn kv_row(#[prop(into)] label: Option<String>, #[prop(into)] value: Option<String>) {
    tessera_components::row::row()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(Dp(0.0), Dp(6.0)),
        )
        .children(move || {
            text(label.clone().unwrap_or_default()).size(Dp(14.0));
            tessera_components::spacer::spacer().modifier(Modifier::new().weight(1.0));
            text(value.clone().unwrap_or_default()).size(Dp(14.0));
        });
}
/// Decodes the embedded mouse illustration into straight-alpha RGBA once.
pub fn mouse_image() -> Option<ImageData> {
    let img = crate::png::decode(crate::asset::MOUSE_PNG)?;
    let mut rgba = Vec::with_capacity(img.px.len() * 4);
    for p in &img.px {
        let a = (p >> 24) & 0xFF;
        let b = p & 0xFF;
        let g = (p >> 8) & 0xFF;
        let r = (p >> 16) & 0xFF;
        if a == 0 {
            rgba.extend_from_slice(&[0, 0, 0, 0]);
        } else {
            let un = |c: u32| -> u8 { ((c * 255 + a / 2) / a).min(255) as u8 };
            rgba.extend_from_slice(&[un(r), un(g), un(b), a as u8]);
        }
    }
    Some(ImageData::from_rgba(rgba, img.w as u32, img.h as u32))
}
