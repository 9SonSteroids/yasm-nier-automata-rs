pub mod app_view;
pub mod editor_view;
pub mod text_input;

use gpui::prelude::*;
use gpui::{ClickEvent, CursorStyle, ElementId, FontWeight, Hsla, Rgba, SharedString, Stateful, div, px, rgba};

// Sleek dark ImGui-inspired surfaces
pub const BG_ROOT: u32 = 0x0e1014;
pub const BG_PANEL: u32 = 0x151820;
pub const BG_CARD: u32 = 0x1b202b;
pub const BG_LIST: u32 = 0x0b0d11;
pub const BG_ROW_HOVER: u32 = 0x161b24;
pub const BG_INPUT: u32 = 0x101319;
pub const BG_TOPBAR: u32 = 0x182334;
pub const BG_HEADER_BLUE: u32 = 0x1d3454;
pub const BG_HEADER_BLUE_HOVER: u32 = 0x26446e;
pub const BG_TAB_ACTIVE: u32 = 0x1f4b7a;
pub const BG_TAB_INACTIVE: u32 = 0x162233;
pub const BORDER_COLOR: u32 = 0x2a3140;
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
    let normal = shift_intensity(accent_hex, -0.15);
    let hover: Hsla = rgb_hex(accent_hex).into();
    let active = shift_intensity(accent_hex, 0.12);

    div()
        .id(id)
        .px(px(7.0))
        .py(px(1.5))
        .rounded(px(2.0))
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .text_color(if disabled {
            hsla_hex(TEXT_MUTED, 0.55)
        } else {
            rgb_hex(0xffffff).into()
        })
        .bg(if disabled {
            rgba(0x2a2f3a66).into()
        } else {
            normal
        })
        .when(!disabled, |el| {
            el.cursor(CursorStyle::PointingHand)
                .hover(move |style| style.bg(hover))
                .active(move |style| style.bg(active))
                .on_click(on_click)
        })
        .child(label.into())
}

pub fn menu_item_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .px(px(6.0))
        .py(px(1.5))
        .rounded(px(2.0))
        .text_size(px(12.0))
        .whitespace_nowrap()
        .cursor(CursorStyle::PointingHand)
        .bg(if active {
            rgb_hex(BG_TAB_ACTIVE)
        } else {
            rgba(0x00000000)
        })
        .text_color(rgb_hex(TEXT_PRIMARY))
        .hover(|style| style.bg(rgb_hex(BG_HEADER_BLUE_HOVER)))
        .on_click(on_click)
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
        .gap(px(5.0))
        .cursor(CursorStyle::PointingHand)
        .on_click(on_click)
        .child(
            div()
                .w(px(13.0))
                .h(px(13.0))
                .rounded(px(2.0))
                .border_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(10.0))
                .font_weight(FontWeight::BOLD)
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
                .text_size(px(11.5))
                .text_color(rgb_hex(TEXT_PRIMARY))
                .child(label.into()),
        )
}
