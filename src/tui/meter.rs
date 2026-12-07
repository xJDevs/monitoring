//! A bar one row tall, with eighth blocks so it grows smoothly. RAM goes from violet to magenta
//! along its length; CPU is solid turquoise.

use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

use crate::theme;

const EIGHTHS: [&str; 9] = [" ", "▏", "▎", "▍", "▌", "▋", "▊", "▉", "█"];

#[derive(Debug, Clone, Copy)]
pub enum MeterFill {
    /// Violet to magenta: the further it reaches, the more it weighs.
    Weight,
    Solid(Color),
}

pub struct Meter {
    pub fraction: f64,
    pub fill: MeterFill,
}

impl Widget for Meter {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let width = f64::from(area.width);
        let filled_eighths = (self.fraction.clamp(0.0, 1.0) * width * 8.0).round() as u32;
        for column in 0..area.width {
            let eighths = filled_eighths.saturating_sub(u32::from(column) * 8).min(8);
            let color = match self.fill {
                MeterFill::Weight => theme::weight_gradient((f64::from(column) + 0.5) / width),
                MeterFill::Solid(color) => color,
            };
            if let Some(cell) = buf.cell_mut((area.x + column, area.y)) {
                cell.set_symbol(EIGHTHS[eighths as usize])
                    .set_fg(color)
                    .set_bg(theme::LINE);
            }
        }
    }
}
