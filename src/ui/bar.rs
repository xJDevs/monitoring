//! A bar that grows smoothly. RAM goes from violet to magenta along its length, so the heaviest
//! reach magenta; CPU is solid turquoise.

use eframe::egui::{Color32, Id, Mesh, Rect, Ui, pos2, vec2};

use crate::theme;

/// How long a bar takes to reach its new value, in seconds.
const ANIMATION_SECONDS: f32 = 0.6;

#[derive(Debug, Clone, Copy)]
pub enum BarFill {
    Weight,
    Solid(Color32),
}

pub fn paint_bar(ui: &Ui, rect: Rect, id: Id, fraction: f32, fill: BarFill) {
    let shown = ui
        .ctx()
        .animate_value_with_time(id, fraction.clamp(0.0, 1.0), ANIMATION_SECONDS);
    let painter = ui.painter();
    let radius = rect.height() / 2.0;
    painter.rect_filled(rect, radius, theme::LINE);
    if shown <= 0.0 {
        return;
    }
    let filled = Rect::from_min_size(
        rect.min,
        vec2((rect.width() * shown).max(rect.height()), rect.height()),
    );
    match fill {
        BarFill::Solid(color) => {
            painter.rect_filled(filled, radius, color);
        }
        BarFill::Weight => paint_gradient(ui, filled, radius, shown),
    }
}

/// Round caps in their own colors, and a mesh between them that blends one into the other.
fn paint_gradient(ui: &Ui, filled: Rect, radius: f32, shown: f32) {
    let painter = ui.painter();
    let start = theme::weight_gradient(0.0);
    let end = theme::weight_gradient(shown);
    let left = filled.left() + radius;
    let right = (filled.right() - radius).max(left);
    painter.circle_filled(pos2(left, filled.center().y), radius, start);
    painter.circle_filled(pos2(right, filled.center().y), radius, end);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(pos2(left, filled.top()), start);
    mesh.colored_vertex(pos2(right, filled.top()), end);
    mesh.colored_vertex(pos2(right, filled.bottom()), end);
    mesh.colored_vertex(pos2(left, filled.bottom()), start);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}
