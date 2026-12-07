//! The three numbers of the Mac (spec A), each with what it is in words: memory in use, memory on
//! disk (swap) and the processor.

use eframe::egui::{Align, Id, Layout, Sense, Ui, vec2};

use super::{
    bar::{BarFill, paint_bar},
    style::{self, Weight},
};
use crate::{
    domain::{
        format::{format_bytes, format_gigabytes_number, format_percent},
        snapshot::Snapshot,
    },
    theme,
};

const BAR_HEIGHT: f32 = 8.0;

pub struct Gauge {
    pub label: &'static str,
    pub value: String,
    pub caption: String,
    pub fraction: f32,
    pub fill: BarFill,
    pub id: &'static str,
}

pub fn mac_gauges(snapshot: &Snapshot) -> [Gauge; 3] {
    let memory = &snapshot.memory;
    let memory_fraction = fraction(memory.used_bytes, memory.total_bytes);
    [
        Gauge {
            label: "Memoria en uso",
            value: format!(
                "{} de {} GB",
                format_gigabytes_number(memory.used_bytes),
                format_gigabytes_number(memory.total_bytes)
            ),
            caption: format!("{} de la memoria", format_percent(memory_fraction * 100.0)),
            fraction: memory_fraction,
            fill: BarFill::Weight,
            id: "gauge:memory",
        },
        Gauge {
            label: "Memoria en disco (swap)",
            value: format_bytes(memory.swap_used_bytes),
            caption: "Lo que no cupo en memoria. Más es más lento.".to_string(),
            fraction: fraction(memory.swap_used_bytes, memory.swap_total_bytes),
            fill: BarFill::Weight,
            id: "gauge:swap",
        },
        Gauge {
            label: "Procesador",
            value: format_percent(snapshot.cpu_percent),
            caption: "De todos sus núcleos juntos.".to_string(),
            fraction: snapshot.cpu_percent / 100.0,
            fill: BarFill::Solid(theme::CPU),
            id: "gauge:cpu",
        },
    ]
}

/// A tile: the label, the big value, its bar and, unless `is_compact`, what it means.
pub fn draw_gauge(ui: &mut Ui, gauge: &Gauge, is_compact: bool) {
    style::tile_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        style::text(ui, gauge.label, 13.0, Weight::Medium, theme::TEXT_MUTED);
        let value_size = if is_compact { 17.0 } else { 22.0 };
        style::text(
            ui,
            gauge.value.clone(),
            value_size,
            Weight::Bold,
            theme::TEXT,
        );
        draw_gauge_bar(ui, gauge);
        if !is_compact {
            style::text(
                ui,
                gauge.caption.clone(),
                12.0,
                Weight::Regular,
                theme::TEXT_MUTED,
            );
        }
    });
}

/// One line for the narrow column: the label and the value side by side, the bar under them.
pub fn draw_gauge_line(ui: &mut Ui, gauge: &Gauge) {
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.horizontal(|ui| {
        style::text(ui, gauge.label, 13.0, Weight::Medium, theme::TEXT_MUTED);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            style::text(ui, gauge.value.clone(), 14.0, Weight::Bold, theme::TEXT);
        });
    });
    draw_gauge_bar(ui, gauge);
}

fn draw_gauge_bar(ui: &mut Ui, gauge: &Gauge) {
    let (bar_rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), BAR_HEIGHT), Sense::hover());
    paint_bar(
        ui,
        bar_rect,
        Id::unique(gauge.id),
        gauge.fraction,
        gauge.fill,
    );
}

fn fraction(part: u64, whole: u64) -> f32 {
    if whole == 0 {
        0.0
    } else {
        part as f32 / whole as f32
    }
}
