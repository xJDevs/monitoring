//! Every color of the app, named by its role. The palette is Orbit's «Cabina Violeta»
//! (especificacion.md, «Diseño»). No other file holds a color.

use ratatui::style::Color;

use crate::domain::status_light::StatusLevel;

/// The screen behind everything.
pub const BACKGROUND: Color = Color::Rgb(0x11, 0x11, 0x13);
/// Each panel.
pub const SURFACE: Color = Color::Rgb(0x18, 0x18, 0x1b);
/// The selected row and the explanation panel.
pub const SURFACE_RAISED: Color = Color::Rgb(0x1e, 0x1e, 0x22);
/// Borders and the empty part of a bar.
pub const LINE: Color = Color::Rgb(0x2a, 0x2a, 0x2f);
/// The border of what has focus but is not the accent.
pub const LINE_STRONG: Color = Color::Rgb(0x36, 0x36, 0x3c);
/// Words.
pub const TEXT: Color = Color::Rgb(0xf2, 0xf2, 0xf4);
/// Secondary text.
pub const TEXT_MUTED: Color = Color::Rgb(0x9a, 0x9a, 0xa2);
/// The accent: RAM bars, selection, focus.
pub const ACCENT: Color = Color::Rgb(0x90, 0x61, 0xff);
/// The accent, deep: behind an app's initial when it has no icon.
pub const ACCENT_DEEP: Color = Color::Rgb(0x6e, 0x45, 0xd6);
/// What weighs, and the red of the status light.
pub const DANGER: Color = Color::Rgb(0xff, 0x2d, 0x78);
/// Text in the danger color.
pub const DANGER_TEXT: Color = Color::Rgb(0xff, 0x6f, 0xa2);
/// The green of the status light: «Todo bien».
pub const OK: Color = Color::Rgb(0xd4, 0xe8, 0x3a);
/// The yellow of the status light.
pub const WARNING: Color = Color::Rgb(0xff, 0x8a, 0x3d);
/// CPU, so it is not confused with RAM.
pub const CPU: Color = Color::Rgb(0x2f, 0xd6, 0xc0);

/// What shows through a transparent icon, as RGBA for the image library.
pub const ICON_BACKGROUND_RGBA: [u8; 4] = [0x18, 0x18, 0x1b, 0xff];

const ACCENT_RGB: (u8, u8, u8) = (0x90, 0x61, 0xff);
const DANGER_RGB: (u8, u8, u8) = (0xff, 0x2d, 0x78);

/// From violet (light) to magenta (heavy), for a `weight` between 0 and 1.
pub fn weight_gradient(weight: f64) -> Color {
    let weight = weight.clamp(0.0, 1.0);
    let mix = |from: u8, to: u8| {
        (f64::from(from) + (f64::from(to) - f64::from(from)) * weight).round() as u8
    };
    Color::Rgb(
        mix(ACCENT_RGB.0, DANGER_RGB.0),
        mix(ACCENT_RGB.1, DANGER_RGB.1),
        mix(ACCENT_RGB.2, DANGER_RGB.2),
    )
}

pub fn status_color(level: StatusLevel) -> Color {
    match level {
        StatusLevel::Fine => OK,
        StatusLevel::Tight => WARNING,
        StatusLevel::Squeezed => DANGER,
    }
}
