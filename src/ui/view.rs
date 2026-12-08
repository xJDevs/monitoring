//! One frame: the footer, the list on the left, the Mac and the explanation fixed on the right and,
//! over everything, the help.

use eframe::egui::{CentralPanel, Panel, ScrollArea, Ui};

use super::{
    app_list,
    closing::ForceQuestion,
    detail_panel,
    footer::{self, FooterState},
    force_dialog, help_window,
    screen::Screen,
    status_card,
    style::{self, GAP},
};

const SIDEBAR_WIDTH: f32 = 360.0;

/// What sits over the list, if anything; it also takes the keys.
#[derive(Debug, Clone, Copy)]
pub enum Overlay<'a> {
    None,
    Help,
    ForceQuestion(&'a ForceQuestion),
}

pub fn draw(ui: &mut Ui, screen: &mut Screen, footer_state: &FooterState, overlay: Overlay) {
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
    match overlay {
        Overlay::None => {}
        Overlay::Help => help_window::draw(ui.ctx(), &mut screen.actions),
        Overlay::ForceQuestion(question) => {
            force_dialog::draw(ui.ctx(), question, &mut screen.actions);
        }
    }
}
