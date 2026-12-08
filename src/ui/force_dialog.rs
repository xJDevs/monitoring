//! `F`: before forcing, a yes. Forcing ends it at once and loses what is not saved.

use eframe::egui::{Button, Context, CornerRadius, Id, Modal, RichText, vec2};

use super::{
    closing::ForceQuestion,
    style::{self, Weight, font},
    ui_action::UiAction,
};
use crate::theme;

pub fn draw(ctx: &Context, question: &ForceQuestion, actions: &mut Vec<UiAction>) {
    let response = Modal::new(Id::unique("force"))
        .frame(style::card_frame())
        .show(ctx, |ui| {
            ui.set_width(380.0);
            let title = format!("¿Forzar el cierre de {}?", question.name);
            style::text(ui, title, 20.0, Weight::Bold, theme::TEXT);
            ui.add_space(8.0);
            style::text(
                ui,
                "Se cierra al instante y se pierde lo que no esté guardado.",
                14.0,
                Weight::Regular,
                theme::TEXT_MUTED,
            );
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                let force = Button::new(
                    RichText::new("Sí, forzar   s")
                        .font(font(14.0, Weight::Medium))
                        .color(theme::DANGER_TEXT),
                )
                .fill(theme::wash(theme::DANGER))
                .corner_radius(CornerRadius::same(8))
                .min_size(vec2(150.0, 32.0));
                if ui.add(force).clicked() {
                    actions.push(UiAction::ConfirmForce);
                }
                let cancel = Button::new(
                    RichText::new("No   Esc")
                        .font(font(14.0, Weight::Medium))
                        .color(theme::TEXT),
                )
                .fill(theme::SURFACE_RAISED)
                .corner_radius(CornerRadius::same(8))
                .min_size(vec2(110.0, 32.0));
                if ui.add(cancel).clicked() {
                    actions.push(UiAction::CancelForce);
                }
            });
        });
    if response.should_close() {
        actions.push(UiAction::CancelForce);
    }
}
