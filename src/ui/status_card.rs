//! The status light (spec A): how the Mac is, what it means, which app weighs the most and what to
//! do; with the three numbers of the Mac next to it.

use eframe::egui::{Align, Layout, Sense, Ui, vec2};

use super::{
    gauge::{draw_gauge, draw_gauge_line, mac_gauges},
    screen::Screen,
    style::{self, GAP, Weight},
};
use crate::theme;

const CULPRIT_ICON_SIZE: f32 = 22.0;

/// Layout 1: the state on the left, big; the three numbers side by side on the right.
pub fn draw_hero(ui: &mut Ui, screen: &mut Screen) {
    style::card_frame().show(ui, |ui| {
        let width = ui.available_width();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(width * 0.4);
                draw_status(ui, screen, 28.0);
            });
            ui.add_space(GAP * 2.0);
            draw_gauges_row(ui, screen, false);
        });
    });
}

/// Layout 2: the state, then the three numbers stacked.
pub fn draw_sidebar(ui: &mut Ui, screen: &mut Screen) {
    style::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        draw_status(ui, screen, 24.0);
        ui.add_space(GAP);
        for gauge in &mac_gauges(screen.snapshot) {
            ui.add_space(GAP / 2.0);
            draw_gauge_line(ui, gauge);
        }
    });
}

/// Layout 3: the state and the three numbers in one band.
pub fn draw_strip(ui: &mut Ui, screen: &mut Screen) {
    style::card_frame().show(ui, |ui| {
        let width = ui.available_width();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(width * 0.36);
                draw_status(ui, screen, 22.0);
            });
            ui.add_space(GAP * 2.0);
            draw_gauges_row(ui, screen, true);
        });
    });
}

fn draw_gauges_row(ui: &mut Ui, screen: &Screen, is_compact: bool) {
    let gauges = mac_gauges(screen.snapshot);
    let width = (ui.available_width() - GAP * 2.0) / 3.0;
    for gauge in &gauges {
        ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            draw_gauge(ui, gauge, is_compact);
        });
        ui.add_space(GAP);
    }
}

fn draw_status(ui: &mut Ui, screen: &mut Screen, headline_size: f32) {
    let status = &screen.snapshot.status;
    let color = theme::status_color(status.level);
    ui.spacing_mut().item_spacing.y = 6.0;
    style::text(ui, status.level.label(), headline_size, Weight::Bold, color);
    style::text(
        ui,
        status.level.meaning(),
        15.0,
        Weight::Regular,
        theme::TEXT,
    );
    if let Some(culprit) = &status.culprit {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let culprit_app = screen
                .snapshot
                .apps
                .iter()
                .find(|app| app.name == culprit.app_name);
            if let Some(app) = culprit_app {
                let size = vec2(CULPRIT_ICON_SIZE, CULPRIT_ICON_SIZE);
                let (icon_rect, _) = ui.allocate_exact_size(size, Sense::hover());
                screen.icons.paint(ui, icon_rect, app);
            }
            style::text(
                ui,
                "Lo que más pesa:",
                14.0,
                Weight::Regular,
                theme::TEXT_MUTED,
            );
            style::text(
                ui,
                culprit.app_name.clone(),
                14.0,
                Weight::Medium,
                theme::TEXT,
            );
            style::text(
                ui,
                culprit.usage.clone(),
                14.0,
                Weight::Medium,
                theme::DANGER_TEXT,
            );
        });
    }
    style::text(
        ui,
        status.advice(),
        13.0,
        Weight::Regular,
        theme::TEXT_MUTED,
    );
}
