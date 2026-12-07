//! The last line: that it is the demo, the three layouts, the keys, and what the agent did last.

use eframe::egui::{Align, Button, CornerRadius, Frame, Layout, Margin, RichText, Ui};

use super::{
    layout_choice::LayoutChoice,
    style::{self, Weight, font},
    ui_action::UiAction,
};
use crate::theme;

const HINTS: &str = "↑↓ moverse · Enter abrir · m p ordenar · ? ayuda";

pub struct FooterState<'a> {
    pub layout: LayoutChoice,
    pub is_demo: bool,
    /// A short message about what just happened, in the accent color.
    pub notice: Option<&'a str>,
    pub last_action: Option<&'a str>,
}

pub fn draw(ui: &mut Ui, state: &FooterState, actions: &mut Vec<UiAction>) {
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
        for choice in LayoutChoice::ALL {
            let is_active = choice == state.layout;
            let words = format!("{}  {}", choice.key(), choice.label());
            let color = if is_active {
                theme::TEXT
            } else {
                theme::TEXT_MUTED
            };
            let fill = if is_active {
                theme::ACCENT_DEEP
            } else {
                theme::SURFACE_RAISED
            };
            let button = Button::new(
                RichText::new(words)
                    .font(font(13.0, Weight::Medium))
                    .color(color),
            )
            .fill(fill)
            .corner_radius(CornerRadius::same(6));
            if ui.add(button).clicked() {
                actions.push(UiAction::SetLayout(choice));
            }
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
