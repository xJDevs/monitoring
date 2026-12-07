//! The explanation (spec C): what the selected row is, whether it can be closed, what happens if it
//! is, and the buttons to do it.

use eframe::egui::{Button, CornerRadius, Frame, Margin, RichText, Sense, Ui, vec2};

use super::{
    screen::{Screen, SelectedRow},
    style::{self, GAP, Weight, font},
    ui_action::UiAction,
};
use crate::{
    domain::{
        app_group::AppKind,
        format::{format_bytes, format_percent},
    },
    theme,
};

/// Layout 2: everything stacked, in the right column.
pub fn draw_panel(ui: &mut Ui, screen: &mut Screen) {
    style::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let Some(selected) = screen.selected_row() else {
            return;
        };
        let mut actions = Vec::new();
        draw_header(ui, screen.icons, &selected, 44.0);
        ui.add_space(GAP);
        draw_explanation(ui, &selected);
        ui.add_space(GAP);
        draw_numbers(ui, &selected);
        ui.add_space(GAP);
        draw_buttons(ui, &selected, &mut actions);
        screen.actions.extend(actions);
    });
}

/// Layouts 1 and 3: who it is, what it is and what to do, side by side in one band.
pub fn draw_strip(ui: &mut Ui, screen: &mut Screen) {
    style::card_frame().show(ui, |ui| {
        let width = ui.available_width();
        ui.set_width(width);
        let Some(selected) = screen.selected_row() else {
            return;
        };
        let mut actions = Vec::new();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(width * 0.28);
                draw_header(ui, screen.icons, &selected, 40.0);
                ui.add_space(8.0);
                draw_numbers(ui, &selected);
            });
            ui.add_space(GAP * 2.0);
            ui.vertical(|ui| {
                ui.set_width(width * 0.46);
                draw_explanation(ui, &selected);
            });
            ui.add_space(GAP * 2.0);
            ui.vertical(|ui| draw_buttons(ui, &selected, &mut actions));
        });
        screen.actions.extend(actions);
    });
}

fn draw_header(
    ui: &mut Ui,
    icons: &mut super::icons::IconSet,
    selected: &SelectedRow,
    icon_size: f32,
) {
    ui.horizontal(|ui| {
        let (icon_rect, _) = ui.allocate_exact_size(vec2(icon_size, icon_size), Sense::hover());
        icons.paint(ui, icon_rect, selected.app);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            style::text(ui, selected.title, 18.0, Weight::Bold, theme::TEXT);
            let kind = match (&selected.app.kind, selected.is_process) {
                (_, true) => format!("Proceso de {}", selected.app.name),
                (AppKind::Bundle { .. }, false) => "App".to_string(),
                (_, false) => "Grupo de procesos".to_string(),
            };
            style::text(ui, kind, 13.0, Weight::Regular, theme::TEXT_MUTED);
        });
    });
}

fn draw_explanation(ui: &mut Ui, selected: &SelectedRow) {
    let explanation = &selected.explanation;
    ui.spacing_mut().item_spacing.y = 4.0;
    style::text(ui, "Qué es", 12.0, Weight::Medium, theme::TEXT_MUTED);
    style::text(
        ui,
        explanation.what_it_is.clone(),
        15.0,
        Weight::Regular,
        theme::TEXT,
    );
    ui.add_space(6.0);
    match explanation.can_close {
        Some(true) => draw_chip(ui, "✓ Se puede cerrar", theme::OK),
        Some(false) => draw_chip(ui, "✕ No lo cierres", theme::DANGER_TEXT),
        None => {}
    }
    if let Some(if_closed) = &explanation.if_closed {
        style::text(
            ui,
            if_closed.clone(),
            14.0,
            Weight::Regular,
            theme::TEXT_MUTED,
        );
    }
}

fn draw_chip(ui: &mut Ui, words: &str, color: eframe::egui::Color32) {
    Frame::NONE
        .fill(theme::wash(color))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| style::text(ui, words, 13.0, Weight::Medium, color));
}

fn draw_numbers(ui: &mut Ui, selected: &SelectedRow) {
    ui.horizontal(|ui| {
        style::text(ui, "Memoria", 13.0, Weight::Regular, theme::TEXT_MUTED);
        style::text(
            ui,
            format_bytes(selected.memory_bytes),
            13.0,
            Weight::Medium,
            theme::TEXT,
        );
        ui.add_space(8.0);
        style::text(ui, "Procesador", 13.0, Weight::Regular, theme::TEXT_MUTED);
        style::text(
            ui,
            format_percent(selected.cpu_percent),
            13.0,
            Weight::Medium,
            theme::CPU,
        );
    });
}

fn draw_buttons(ui: &mut Ui, selected: &SelectedRow, actions: &mut Vec<UiAction>) {
    let can_close = selected.explanation.can_close == Some(true);
    ui.spacing_mut().item_spacing.y = 8.0;
    let close = Button::new(
        RichText::new("Cerrar   c")
            .font(font(14.0, Weight::Medium))
            .color(theme::TEXT),
    )
    .fill(theme::ACCENT_DEEP)
    .corner_radius(CornerRadius::same(8))
    .min_size(vec2(150.0, 32.0));
    if ui.add_enabled(can_close, close).clicked() {
        actions.push(UiAction::CloseSelected { is_forced: false });
    }
    let force = Button::new(
        RichText::new("Forzar   F")
            .font(font(14.0, Weight::Medium))
            .color(theme::DANGER_TEXT),
    )
    .fill(theme::wash(theme::DANGER))
    .corner_radius(CornerRadius::same(8))
    .min_size(vec2(150.0, 32.0));
    if ui.add_enabled(can_close, force).clicked() {
        actions.push(UiAction::CloseSelected { is_forced: true });
    }
}
