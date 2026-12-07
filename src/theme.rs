//! Every color of the app, named by its role. The palette is Orbit's «Cabina Violeta»
//! (especificacion.md, «Diseño»). No other file holds a color.

use ratatui::style::Color;

/// The screen behind everything.
pub const BACKGROUND: Color = Color::Rgb(0x11, 0x11, 0x13);
/// Secondary text.
pub const TEXT_MUTED: Color = Color::Rgb(0x9a, 0x9a, 0xa2);
