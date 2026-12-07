//! A bar that grows smoothly. RAM goes from violet to magenta along its length, so the heaviest
//! reach magenta; CPU is solid turquoise.

use std::time::Duration;

use eframe::egui::{Color32, Id, Mesh, Rect, Ui, pos2, vec2};

use crate::theme;

/// How long a bar takes to reach its new value, in seconds.
const ANIMATION_SECONDS: f32 = 0.6;
/// A change smaller than this share of the bar jumps without animating: the numbers move a little
/// with every reading, and animating each of those would keep the window drawing all the time.
const SMALL_CHANGE: f32 = 0.03;
const FRAME_INTERVAL: Duration = Duration::from_millis(16);

#[derive(Debug, Clone, Copy)]
pub enum BarFill {
    Weight,
    Solid(Color32),
}

pub fn paint_bar(ui: &Ui, rect: Rect, id: Id, fraction: f32, fill: BarFill) {
    let shown = animated_fraction(ui, id, fraction.clamp(0.0, 1.0));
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

/// Where a bar is going: from what it showed to its new value, since `started_at` seconds.
#[derive(Debug, Clone, Copy)]
struct BarMotion {
    from: f32,
    to: f32,
    started_at: f64,
}

impl BarMotion {
    fn still(fraction: f32, now: f64) -> Self {
        Self {
            from: fraction,
            to: fraction,
            started_at: now,
        }
    }

    /// Eased out: fast at first, gentle at the end.
    fn at(&self, now: f64) -> f32 {
        let progress = ((now - self.started_at) / f64::from(ANIMATION_SECONDS)).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - progress as f32).powi(3);
        self.from + (self.to - self.from) * eased
    }
}

/// egui's own animation asks for a new frame right away, with no cap when the window is covered;
/// this one asks for at most 60 a second, and only while a bar moves.
fn animated_fraction(ui: &Ui, id: Id, target: f32) -> f32 {
    let now = ui.input(|input| input.time);
    let motion = ui.data_mut(|data| {
        let motion = match data.get_temp::<BarMotion>(id) {
            Some(motion) if motion.to == target => motion,
            Some(motion) if (motion.at(now) - target).abs() >= SMALL_CHANGE => BarMotion {
                from: motion.at(now),
                to: target,
                started_at: now,
            },
            _ => BarMotion::still(target, now),
        };
        data.insert_temp(id, motion);
        motion
    });
    let shown = motion.at(now);
    if shown != motion.to {
        ui.ctx().request_repaint_after(FRAME_INTERVAL);
    }
    shown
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
