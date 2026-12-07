//! `?`: the keys and what the mouse does. It always ends with Johel's signature, in the muted color.

use eframe::egui::{Context, CornerRadius, Frame, Id, Margin, Modal};

use super::{
    style::{self, Weight},
    ui_action::UiAction,
};
use crate::theme;

const KEYS: &[(&str, &str)] = &[
    ("↑ ↓", "moverse por la lista"),
    ("Enter", "abrir o cerrar una app"),
    ("Esc", "volver"),
    ("m", "ordenar por memoria"),
    ("p", "ordenar por procesador"),
    ("c", "cerrar la app, como Cmd+Q"),
    ("F", "forzar el cierre"),
    ("1 2 3", "cambiar de diseño"),
    ("?", "esta ayuda"),
];
const MOUSE: &str = "Con el mouse: clic para ver qué es, doble clic para abrir.";
const SIGNATURE: &str = "made with ♥ by @johelgr";

pub fn draw(ctx: &Context, actions: &mut Vec<UiAction>) {
    let response = Modal::new(Id::unique("help"))
        .frame(style::card_frame())
        .show(ctx, |ui| {
            ui.set_width(380.0);
            style::text(ui, "Teclas", 20.0, Weight::Bold, theme::TEXT);
            ui.add_space(10.0);
            for (key, action) in KEYS {
                ui.horizontal(|ui| {
                    Frame::NONE
                        .fill(theme::SURFACE_RAISED)
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(8, 3))
                        .show(ui, |ui| {
                            ui.set_min_width(48.0);
                            style::text(ui, *key, 13.0, Weight::Bold, theme::ACCENT);
                        });
                    style::text(ui, *action, 14.0, Weight::Regular, theme::TEXT);
                });
            }
            ui.add_space(10.0);
            style::text(ui, MOUSE, 13.0, Weight::Regular, theme::TEXT_MUTED);
            ui.add_space(16.0);
            style::text(ui, SIGNATURE, 12.0, Weight::Regular, theme::TEXT_MUTED);
        });
    if response.should_close() {
        actions.push(UiAction::CloseHelp);
    }
}
