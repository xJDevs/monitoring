//! The status light (spec A): how the Mac is, what it means, which app weighs the most and what to
//! do; with the three numbers of the Mac under it.

use eframe::egui::{Sense, Ui, vec2};

use super::{
    gauge::{draw_gauge, mac_gauges},
    screen::Screen,
    style::{self, GAP, Weight},
};
use crate::theme;

const CULPRIT_ICON_SIZE: f32 = 22.0;
const HEADLINE_SIZE: f32 = 24.0;

/// The state, what it means and what to do, then the three numbers of the Mac.
pub fn draw(ui: &mut Ui, screen: &mut Screen) {
    style::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        draw_status(ui, screen);
        ui.add_space(GAP);
        for gauge in &mac_gauges(screen.snapshot) {
            ui.add_space(GAP / 2.0);
            draw_gauge(ui, gauge);
        }
    });
}

fn draw_status(ui: &mut Ui, screen: &mut Screen) {
    let status = &screen.snapshot.status;
    let color = theme::status_color(status.level);
    ui.spacing_mut().item_spacing.y = 6.0;
    style::text(ui, status.level.label(), HEADLINE_SIZE, Weight::Bold, color);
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
