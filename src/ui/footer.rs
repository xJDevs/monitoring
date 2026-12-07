//! The last line: whether it is the demo, the keys, and what the agent did last.

use eframe::egui::{Align, CornerRadius, Frame, Layout, Margin, Ui};

use super::style::{self, Weight};
use crate::theme;

const HINTS: &str = "↑↓ moverse · Enter abrir · m p ordenar · ? ayuda";

pub struct FooterState<'a> {
    pub is_demo: bool,
    /// A short message about what just happened, in the accent color.
    pub notice: Option<&'a str>,
    pub last_action: Option<&'a str>,
}

pub fn draw(ui: &mut Ui, state: &FooterState) {
    ui.horizontal(|ui| {
        if state.is_demo {
            Frame::NONE
                .fill(theme::wash(theme::ACCENT))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    style::text(
                        ui,
                        "DEMO · datos inventados",
                        12.0,
                        Weight::Medium,
                        theme::ACCENT,
                    )
                });
            ui.add_space(8.0);
        }
        ui.add_space(8.0);
        style::text(ui, HINTS, 12.0, Weight::Regular, theme::TEXT_MUTED);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            match (state.notice, state.last_action) {
                (Some(notice), _) => style::text(ui, notice, 13.0, Weight::Medium, theme::ACCENT),
                (None, Some(action)) => {
                    style::text(ui, action, 12.0, Weight::Regular, theme::TEXT_MUTED);
                    style::text(ui, "●", 10.0, Weight::Regular, theme::OK);
                }
                (None, None) => {}
            }
        });
    });
}
