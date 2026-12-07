//! One frame: the footer, the list on the left, the Mac and the explanation fixed on the right and,
//! over everything, the help.

use eframe::egui::{CentralPanel, Panel, ScrollArea, Ui};

use super::{
    app_list, detail_panel,
    footer::{self, FooterState},
    help_window,
    screen::Screen,
    status_card,
    style::{self, GAP},
};

const SIDEBAR_WIDTH: f32 = 360.0;

pub fn draw(ui: &mut Ui, screen: &mut Screen, footer_state: &FooterState, is_help_open: bool) {
    Panel::bottom("footer")
        .frame(style::page_frame())
        .show_separator_line(false)
        .show(ui, |ui| footer::draw(ui, footer_state));
    Panel::right("sidebar")
        .exact_size(SIDEBAR_WIDTH)
        .resizable(false)
        .frame(style::page_frame())
        .show_separator_line(false)
        .show(ui, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                status_card::draw(ui, screen);
                ui.add_space(GAP);
                detail_panel::draw(ui, screen);
            });
        });
    CentralPanel::default()
        .frame(style::page_frame())
        .show(ui, |ui| app_list::draw(ui, screen));
    if is_help_open {
        help_window::draw(ui.ctx(), &mut screen.actions);
    }
}
