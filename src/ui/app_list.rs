//! The main list (spec B): one row per app with its icon, how many processes, memory with its bar
//! and processor. A click explains it; a double click (or Enter) opens it to show its processes.

use eframe::egui::{Align2, CursorIcon, Id, Rect, Response, ScrollArea, Sense, Ui, pos2, vec2};

use super::{
    list_columns::{Columns, Numbers, paint_numbers},
    rows::{Row, RowTarget},
    screen::Screen,
    style::{self, Weight, font},
    ui_action::UiAction,
};
use crate::{
    domain::{
        app_group::{AppGroup, AppKind, SortKey},
        format::format_count,
    },
    theme,
};

const APP_ROW_HEIGHT: f32 = 50.0;
const PROCESS_ROW_HEIGHT: f32 = 30.0;
const ICON_SIZE: f32 = 30.0;
const NAME_LEFT: f32 = 56.0;

/// Draws every row inside the «Apps» panel.
pub fn draw(ui: &mut Ui, screen: &mut Screen) {
    style::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            style::text(ui, "Apps", 17.0, Weight::Bold, theme::TEXT);
            style::text(
                ui,
                "· clic para ver qué es, doble clic para abrir",
                13.0,
                Weight::Regular,
                theme::TEXT_MUTED,
            );
        });
        ui.add_space(8.0);
        draw_header(ui, screen);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for row_index in 0..screen.rows.len() {
                draw_row(ui, screen, row_index);
            }
        });
    });
}

fn draw_header(ui: &mut Ui, screen: &mut Screen) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    let columns = Columns::for_rect(rect);
    let painter = ui.painter();
    let header_font = font(12.0, Weight::Medium);
    painter.text(
        pos2(rect.left() + NAME_LEFT, rect.center().y),
        Align2::LEFT_CENTER,
        "App",
        header_font.clone(),
        theme::TEXT_MUTED,
    );
    for (key, label, right) in [
        (SortKey::Memory, "Memoria", columns.memory_right),
        (SortKey::Cpu, "Procesador", columns.cpu_right),
    ] {
        let is_active = screen.sort == key;
        let text = if is_active {
            format!("{label} ▼")
        } else {
            label.to_string()
        };
        let color = if is_active {
            theme::ACCENT
        } else {
            theme::TEXT_MUTED
        };
        let label_rect = ui.painter().text(
            pos2(right, rect.center().y),
            Align2::RIGHT_CENTER,
            text,
            header_font.clone(),
            color,
        );
        let response = ui.interact(
            label_rect.expand(4.0),
            Id::unique(("sort", label)),
            Sense::click(),
        );
        if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            screen.actions.push(UiAction::Sort(key));
        }
    }
    let painter = ui.painter();
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        (1.0, theme::LINE),
    );
}

fn draw_row(ui: &mut Ui, screen: &mut Screen, row_index: usize) {
    let row = &screen.rows[row_index];
    let is_app = matches!(row.target, RowTarget::App(_));
    let height = if is_app {
        APP_ROW_HEIGHT
    } else {
        PROCESS_ROW_HEIGHT
    };
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let is_selected = row_index == screen.selected;
    paint_background(ui, rect, &response, is_selected);
    if is_selected && screen.should_scroll_to_selected {
        response.scroll_to_me(None);
    }
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.clicked() {
        screen.actions.push(UiAction::Select(row.key.clone()));
    }
    if response.double_clicked() {
        screen.actions.push(UiAction::ToggleExpanded);
    }
    let columns = Columns::for_rect(rect);
    match row.target {
        RowTarget::App(app_index) => {
            paint_app_row(ui, screen, rect, &columns, app_index, row_index)
        }
        RowTarget::Process { app, process } => {
            paint_process_row(ui, screen, rect, &columns, app, process)
        }
    }
}

fn paint_background(ui: &Ui, rect: Rect, response: &Response, is_selected: bool) {
    let painter = ui.painter();
    if is_selected {
        painter.rect_filled(rect, 10.0, theme::SURFACE_RAISED);
        let stripe = Rect::from_center_size(
            pos2(rect.left() + 2.0, rect.center().y),
            vec2(3.0, rect.height() * 0.55),
        );
        painter.rect_filled(stripe, 2.0, theme::ACCENT);
    } else if response.hovered() {
        painter.rect_filled(rect, 10.0, theme::SURFACE_RAISED.gamma_multiply(0.6));
    }
}

fn paint_app_row(
    ui: &Ui,
    screen: &mut Screen,
    rect: Rect,
    columns: &Columns,
    app_index: usize,
    row_index: usize,
) {
    let app = &screen.snapshot.apps[app_index];
    let icon_rect = Rect::from_center_size(
        pos2(rect.left() + 12.0 + ICON_SIZE / 2.0, rect.center().y),
        vec2(ICON_SIZE, ICON_SIZE),
    );
    screen.icons.paint(ui, icon_rect, app);
    let painter = ui.painter();
    let name_x = rect.left() + NAME_LEFT;
    painter.text(
        pos2(name_x, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        &app.name,
        font(15.0, Weight::Medium),
        theme::TEXT,
    );
    painter.text(
        pos2(name_x, rect.center().y + 10.0),
        Align2::LEFT_CENTER,
        subtitle(app),
        font(12.0, Weight::Regular),
        theme::TEXT_MUTED,
    );
    let fraction = app.memory_bytes() as f32 / screen.max_memory_bytes() as f32;
    let numbers = Numbers {
        is_measured: app.is_measured(),
        memory_bytes: app.memory_bytes(),
        cpu_percent: app.cpu_percent(),
        fraction,
        size: 15.0,
        bar_height: 8.0,
    };
    paint_numbers(ui, rect, columns, &numbers, Id::unique(("row", &app.name)));
    let is_open = screen.rows.get(row_index + 1).is_some_and(
        |next: &Row| matches!(next.target, RowTarget::Process { app, .. } if app == app_index),
    );
    let chevron = if is_open { "⌄" } else { "›" };
    ui.painter().text(
        pos2(columns.chevron, rect.center().y),
        Align2::CENTER_CENTER,
        chevron,
        font(18.0, Weight::Regular),
        theme::TEXT_MUTED,
    );
}

/// How many processes (and sessions), and how many of them macOS does not let be measured.
fn subtitle(app: &AppGroup) -> String {
    let processes = format_count(app.process_count(), "proceso", "procesos");
    let counted = match &app.kind {
        AppKind::Project { session_count, .. } => {
            let sessions = format_count(*session_count, "sesión", "sesiones");
            format!("{sessions} · {processes}")
        }
        _ => processes,
    };
    match app.unmeasured_count() {
        0 => counted,
        unmeasured if app.kind == AppKind::System => {
            format!("{counted} · macOS no deja medir {unmeasured}")
        }
        _ if !app.is_measured() => format!("{counted} · corre como administrador"),
        unmeasured => format!("{counted} · {unmeasured} sin medir"),
    }
}

fn paint_process_row(
    ui: &Ui,
    screen: &Screen,
    rect: Rect,
    columns: &Columns,
    app_index: usize,
    process_index: usize,
) {
    let process = &screen.snapshot.apps[app_index].processes[process_index];
    let painter = ui.painter();
    painter.text(
        pos2(rect.left() + 34.0, rect.center().y),
        Align2::LEFT_CENTER,
        "└",
        font(13.0, Weight::Regular),
        theme::LINE_STRONG,
    );
    painter.text(
        pos2(rect.left() + NAME_LEFT, rect.center().y),
        Align2::LEFT_CENTER,
        &process.name,
        font(13.0, Weight::Regular),
        theme::TEXT,
    );
    let fraction = process.memory_bytes as f32 / screen.max_memory_bytes() as f32;
    let numbers = Numbers {
        is_measured: process.is_measured,
        memory_bytes: process.memory_bytes,
        cpu_percent: process.cpu_percent,
        fraction,
        size: 13.0,
        bar_height: 4.0,
    };
    paint_numbers(
        ui,
        rect,
        columns,
        &numbers,
        Id::unique(("process", process.pid)),
    );
}
