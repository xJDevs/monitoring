//! The columns of the list: where memory, its bar and the processor go in a row, and how they are
//! painted.

use eframe::egui::{Align2, Id, Rect, Ui, pos2};

use super::{
    bar::{BarFill, paint_bar},
    style::{Weight, font},
};
use crate::{
    domain::format::{format_bytes, format_percent},
    theme,
};

const MIN_WIDTH_FOR_BAR: f32 = 560.0;
/// In place of a number macOS does not let be read.
pub const UNMEASURED: &str = "—";

/// Where each number goes, measured from the right edge of the row.
pub struct Columns {
    pub memory_right: f32,
    pub bar: Option<(f32, f32)>,
    pub cpu_right: f32,
    pub chevron: f32,
}

impl Columns {
    pub fn for_rect(rect: Rect) -> Self {
        let chevron = rect.right() - 18.0;
        let cpu_right = chevron - 22.0;
        let bar_right = cpu_right - 86.0;
        let has_bar = rect.width() >= MIN_WIDTH_FOR_BAR;
        let bar_width = (rect.width() * 0.22).clamp(110.0, 220.0);
        let bar = has_bar.then_some((bar_right - bar_width, bar_right));
        let memory_right = bar.map_or(bar_right, |(left, _)| left - 18.0);
        Self {
            memory_right,
            bar,
            cpu_right,
            chevron,
        }
    }
}

pub struct Numbers {
    /// `false` when macOS does not let them be read: a dash instead of a made-up 0.
    pub is_measured: bool,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
    pub fraction: f32,
    pub size: f32,
    pub bar_height: f32,
}

pub fn paint_numbers(ui: &Ui, rect: Rect, columns: &Columns, numbers: &Numbers, bar_id: Id) {
    let painter = ui.painter();
    let y = rect.center().y;
    let (memory, cpu) = if numbers.is_measured {
        (
            format_bytes(numbers.memory_bytes),
            format_percent(numbers.cpu_percent),
        )
    } else {
        (UNMEASURED.to_string(), UNMEASURED.to_string())
    };
    painter.text(
        pos2(columns.memory_right, y),
        Align2::RIGHT_CENTER,
        memory,
        font(numbers.size, Weight::Medium),
        theme::TEXT,
    );
    painter.text(
        pos2(columns.cpu_right, y),
        Align2::RIGHT_CENTER,
        cpu,
        font(numbers.size - 1.0, Weight::Regular),
        theme::CPU,
    );
    if let Some((left, right)) = columns.bar {
        let bar_rect = Rect::from_min_max(
            pos2(left, y - numbers.bar_height / 2.0),
            pos2(right, y + numbers.bar_height / 2.0),
        );
        paint_bar(ui, bar_rect, bar_id, numbers.fraction, BarFill::Weight);
    }
}
