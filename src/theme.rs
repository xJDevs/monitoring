//! Every color of the app, named by its role. The palette is Orbit's «Cabina Violeta»
//! (especificacion.md, «Diseño»). No other file holds a color.

use eframe::egui::Color32;

use crate::domain::status_light::StatusLevel;

/// The window behind everything.
pub const BACKGROUND: Color32 = Color32::from_rgb(0x11, 0x11, 0x13);
/// Each panel.
pub const SURFACE: Color32 = Color32::from_rgb(0x18, 0x18, 0x1b);
/// The selected row, the tiles inside a panel, the explanation.
pub const SURFACE_RAISED: Color32 = Color32::from_rgb(0x1e, 0x1e, 0x22);
/// Borders and the empty part of a bar.
pub const LINE: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2f);
/// Stronger borders and the background of a text icon.
pub const LINE_STRONG: Color32 = Color32::from_rgb(0x36, 0x36, 0x3c);
/// Words.
pub const TEXT: Color32 = Color32::from_rgb(0xf2, 0xf2, 0xf4);
/// Secondary text.
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x9a, 0x9a, 0xa2);
/// The accent: RAM bars, selection, focus.
pub const ACCENT: Color32 = Color32::from_rgb(0x90, 0x61, 0xff);
/// The accent, deep: the chosen layout, behind an app's initial when it has no icon.
pub const ACCENT_DEEP: Color32 = Color32::from_rgb(0x6e, 0x45, 0xd6);
/// What weighs, and the red of the status light.
pub const DANGER: Color32 = Color32::from_rgb(0xff, 0x2d, 0x78);
/// Text in the danger color.
pub const DANGER_TEXT: Color32 = Color32::from_rgb(0xff, 0x6f, 0xa2);
/// The green of the status light: «Todo bien».
pub const OK: Color32 = Color32::from_rgb(0xd4, 0xe8, 0x3a);
/// The yellow of the status light.
pub const WARNING: Color32 = Color32::from_rgb(0xff, 0x8a, 0x3d);
/// CPU, so it is not confused with RAM.
pub const CPU: Color32 = Color32::from_rgb(0x2f, 0xd6, 0xc0);
/// What an image is drawn with when it keeps its own colors.
pub const IMAGE_TINT: Color32 = Color32::WHITE;

/// How much of a color shows behind a chip or a card of that color.
pub const WASH: f32 = 0.14;

/// From violet (light) to magenta (heavy), for a `weight` between 0 and 1.
pub fn weight_gradient(weight: f32) -> Color32 {
    ACCENT.lerp_to_gamma(DANGER, weight.clamp(0.0, 1.0))
}

pub fn status_color(level: StatusLevel) -> Color32 {
    match level {
        StatusLevel::Fine => OK,
        StatusLevel::Tight => WARNING,
        StatusLevel::Squeezed => DANGER,
    }
}

/// A color, faint, for what sits behind words of that color.
pub fn wash(color: Color32) -> Color32 {
    color.gamma_multiply(WASH)
}
