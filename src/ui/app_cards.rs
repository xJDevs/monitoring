//! Layout 3: the heaviest apps as big cards, with a big icon.

use eframe::egui::{Align, CursorIcon, Id, Layout, Sense, Stroke, Ui, vec2};

use super::{
    bar::{BarFill, paint_bar},
    rows::{RowKey, RowTarget},
    screen::Screen,
    style::{self, GAP, Weight},
    ui_action::UiAction,
};
use crate::{
    domain::format::{format_bytes, format_percent},
    theme,
};

pub const CARD_COUNT: usize = 5;
const ICON_SIZE: f32 = 44.0;

pub fn draw(ui: &mut Ui, screen: &mut Screen) {
    let count = screen.snapshot.apps.len().min(CARD_COUNT);
    if count == 0 {
        return;
    }
    let width = (ui.available_width() - GAP * (count - 1) as f32) / count as f32;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        for app_index in 0..count {
            ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                draw_card(ui, screen, app_index);
            });
        }
    });
}

fn draw_card(ui: &mut Ui, screen: &mut Screen, app_index: usize) {
    let is_selected = screen
        .rows
        .get(screen.selected)
        .is_some_and(|row| row.target == RowTarget::App(app_index));
    let border = if is_selected {
        theme::ACCENT
    } else {
        theme::LINE
    };
    let frame =
        style::card_frame().stroke(Stroke::new(if is_selected { 2.0 } else { 1.0 }, border));
    let app = &screen.snapshot.apps[app_index];
    let response = frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            let (icon_rect, _) = ui.allocate_exact_size(vec2(ICON_SIZE, ICON_SIZE), Sense::hover());
            screen.icons.paint(ui, icon_rect, app);
            ui.add_space(6.0);
            style::text(ui, app.name.clone(), 15.0, Weight::Bold, theme::TEXT);
            style::text(
                ui,
                format_bytes(app.memory_bytes()),
                22.0,
                Weight::Bold,
                theme::TEXT,
            );
            let cpu = format!("{} de procesador", format_percent(app.cpu_percent()));
            style::text(ui, cpu, 13.0, Weight::Regular, theme::CPU);
            let count = app.process_count();
            let processes = if count == 1 {
                "1 proceso".to_string()
            } else {
                format!("{count} procesos")
            };
            style::text(ui, processes, 12.0, Weight::Regular, theme::TEXT_MUTED);
            ui.add_space(4.0);
            let (bar_rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
            let fraction = app.memory_bytes() as f32 / screen.max_memory_bytes() as f32;
            paint_bar(
                ui,
                bar_rect,
                Id::unique(("card", &app.name)),
                fraction,
                BarFill::Weight,
            );
        })
        .response;
    let response = ui.interact(
        response.rect,
        Id::unique(("card", app_index)),
        Sense::click(),
    );
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.clicked() || response.double_clicked() {
        screen
            .actions
            .push(UiAction::Select(RowKey::App(app.name.clone())));
    }
    if response.double_clicked() {
        screen.actions.push(UiAction::ToggleExpanded);
    }
}
