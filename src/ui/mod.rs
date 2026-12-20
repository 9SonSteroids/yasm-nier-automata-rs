pub mod app_view;
pub mod text_input;

use gpui::prelude::*;
use gpui::{
    ClickEvent, CursorStyle, ElementId, Hsla, Rgba, SharedString, Stateful, div, px, rgba,
};

// Base surfaces
pub const BG_ROOT: u32 = 0x121418;
pub const BG_PANEL: u32 = 0x1a1d24;
pub const BG_CARD: u32 = 0x222630;
pub const BG_INPUT: u32 = 0x15181f;
pub const BORDER_COLOR: u32 = 0x313744;
pub const TEXT_PRIMARY: u32 = 0xe8ecf2;
pub const TEXT_MUTED: u32 = 0x9aa3b2;

// Accent colors ported from Eveldee/YASM.NieRAutomata OverlayColors.cs
pub const VALUE_COLOR: u32 = 0xfca103;
pub const INFO_COLOR: u32 = 0x0394fc;
pub const INFO_COLOR_SECONDARY: u32 = 0x06b2ff;
pub const WARNING_COLOR: u32 = 0xfcd303;
pub const ERROR_COLOR: u32 = 0xe5484d;
pub const TITLE_COLOR: u32 = 0xc26bff;
pub const SUCCESS_COLOR: u32 = 0x28b824;

pub fn rgb_hex(hex: u32) -> Rgba {
    let r = ((hex >> 16) & 0xff) as f32 / 255.0;
    let g = ((hex >> 8) & 0xff) as f32 / 255.0;
    let b = (hex & 0xff) as f32 / 255.0;
    Rgba { r, g, b, a: 1.0 }
}

pub fn hsla_hex(hex: u32, alpha: f32) -> Hsla {
    let mut c: Hsla = rgb_hex(hex).into();
    c.a = alpha;
    c
}

/// Intensity shift matching YASM's `VectorExtensions.AddIntensity`.
pub fn shift_intensity(hex: u32, delta: f32) -> Hsla {
    let r = (((hex >> 16) & 0xff) as f32 / 255.0 + delta).clamp(0.0, 1.0);
    let g = (((hex >> 8) & 0xff) as f32 / 255.0 + delta).clamp(0.0, 1.0);
    let b = ((hex & 0xff) as f32 / 255.0 + delta).clamp(0.0, 1.0);
    Rgba { r, g, b, a: 1.0 }.into()
}

pub fn colored_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    accent_hex: u32,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> Stateful<gpui::Div> {
    let normal = shift_intensity(accent_hex, -0.18);
    let hover = shift_intensity(accent_hex, -0.04);
    let active = shift_intensity(accent_hex, 0.08);
    let border = shift_intensity(accent_hex, -0.05);

    div()
        .id(id)
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(5.0))
        .border_1()
        .text_size(px(13.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(if disabled {
            hsla_hex(TEXT_MUTED, 0.7)
        } else {
            rgb_hex(0xffffff).into()
        })
        .bg(if disabled {
            rgba(0x2a2f3a88).into()
        } else {
            normal
        })
        .border_color(if disabled {
            hsla_hex(BORDER_COLOR, 0.7)
        } else {
            border
        })
        .when(!disabled, |el| {
            el.cursor(CursorStyle::PointingHand)
                .hover(move |style| style.bg(hover))
                .active(move |style| style.bg(active))
                .on_click(on_click)
        })
        .child(label.into())
}

pub fn checkbox(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    checked: bool,
    on_click: impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .cursor(CursorStyle::PointingHand)
        .on_click(on_click)
        .child(
            div()
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(3.0))
                .border_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(11.0))
                .font_weight(gpui::FontWeight::BOLD)
                .border_color(if checked {
                    rgb_hex(INFO_COLOR)
                } else {
                    rgb_hex(BORDER_COLOR)
                })
                .bg(if checked {
                    rgb_hex(INFO_COLOR)
                } else {
                    rgb_hex(BG_INPUT)
                })
                .text_color(rgb_hex(0xffffff))
                .when(checked, |el| el.child("✓")),
        )
        .child(
            div()
                .text_size(px(13.0))
                .text_color(rgb_hex(TEXT_PRIMARY))
                .child(label.into()),
        )
}
