//! One frame: the footer, the chosen layout and, over everything, the help.

use eframe::egui::{CentralPanel, Panel, ScrollArea, Ui};

use super::{
    app_cards::{self, CARD_COUNT},
    app_list, detail_panel,
    footer::{self, FooterState},
    help_window,
    layout_choice::LayoutChoice,
    rows::RowTarget,
    screen::Screen,
    status_card,
    style::{self, GAP},
};

const SIDEBAR_WIDTH: f32 = 360.0;

pub fn draw(ui: &mut Ui, screen: &mut Screen, footer_state: &FooterState, is_help_open: bool) {
    Panel::bottom("footer")
        .frame(style::page_frame())
        .show_separator_line(false)
        .show(ui, |ui| footer::draw(ui, footer_state, &mut screen.actions));
    match footer_state.layout {
        LayoutChoice::Banner => draw_banner_layout(ui, screen),
        LayoutChoice::Split => draw_split_layout(ui, screen),
        LayoutChoice::Cards => draw_cards_layout(ui, screen),
    }
    if is_help_open {
        help_window::draw(ui.ctx(), &mut screen.actions);
    }
}

/// Layout 1: the status light big on top, the list in the middle, the explanation below.
fn draw_banner_layout(ui: &mut Ui, screen: &mut Screen) {
    Panel::top("status")
        .frame(style::page_frame())
        .show_separator_line(false)
        .show(ui, |ui| status_card::draw_hero(ui, screen));
    Panel::bottom("detail")
        .frame(style::page_frame())
        .show_separator_line(false)
        .show(ui, |ui| detail_panel::draw_strip(ui, screen));
    let all_rows: Vec<usize> = (0..screen.rows.len()).collect();
    CentralPanel::default()
        .frame(style::page_frame())
        .show(ui, |ui| app_list::draw(ui, screen, &all_rows, "Apps"));
}

/// Layout 2: the list on the left; the Mac and the explanation fixed on the right.
fn draw_split_layout(ui: &mut Ui, screen: &mut Screen) {
    Panel::right("sidebar")
        .exact_size(SIDEBAR_WIDTH)
        .resizable(false)
        .frame(style::page_frame())
        .show_separator_line(false)
        .show(ui, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                status_card::draw_sidebar(ui, screen);
                ui.add_space(GAP);
                detail_panel::draw_panel(ui, screen);
            });
        });
    let all_rows: Vec<usize> = (0..screen.rows.len()).collect();
    CentralPanel::default()
        .frame(style::page_frame())
        .show(ui, |ui| app_list::draw(ui, screen, &all_rows, "Apps"));
}

/// Layout 3: the heaviest five as cards, the rest as a list.
fn draw_cards_layout(ui: &mut Ui, screen: &mut Screen) {
    Panel::top("status")
        .frame(style::page_frame())
        .show_separator_line(false)
        .show(ui, |ui| status_card::draw_strip(ui, screen));
    Panel::top("cards")
        .frame(style::page_frame())
        .show_separator_line(false)
        .show(ui, |ui| app_cards::draw(ui, screen));
    Panel::bottom("detail")
        .frame(style::page_frame())
        .show_separator_line(false)
        .show(ui, |ui| detail_panel::draw_strip(ui, screen));
    let rest: Vec<usize> = screen
        .rows
        .iter()
        .enumerate()
        .filter(
            |(_, row)| !matches!(row.target, RowTarget::App(app_index) if app_index < CARD_COUNT),
        )
        .map(|(row_index, _)| row_index)
        .collect();
    CentralPanel::default()
        .frame(style::page_frame())
        .show(ui, |ui| app_list::draw(ui, screen, &rest, "El resto"));
}
