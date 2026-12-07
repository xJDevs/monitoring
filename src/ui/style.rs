//! How the window looks: the Mac's font, the dark palette, the sizes of text.

use std::sync::Arc;

use eframe::egui::{
    self, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin,
    Stroke, Visuals,
};

use crate::{
    system::system_fonts::{self, BOLD_FACE, MEDIUM_FACE, REGULAR_FACE},
    theme,
};

const MEDIUM_FAMILY: &str = "medium";
const BOLD_FAMILY: &str = "bold";
pub const PAGE_MARGIN: i8 = 16;
pub const GAP: f32 = 12.0;
pub const CARD_RADIUS: u8 = 14;
pub const TILE_RADIUS: u8 = 10;

#[derive(Debug, Clone, Copy)]
pub enum Weight {
    Regular,
    Medium,
    Bold,
}

pub fn font(size: f32, weight: Weight) -> FontId {
    let family = match weight {
        Weight::Regular => FontFamily::Proportional,
        Weight::Medium => FontFamily::Name(MEDIUM_FAMILY.into()),
        Weight::Bold => FontFamily::Name(BOLD_FAMILY.into()),
    };
    FontId::new(size, family)
}

pub fn install(ctx: &Context) {
    ctx.set_fonts(font_definitions());
    let mut visuals = Visuals::dark();
    visuals.panel_fill = theme::BACKGROUND;
    visuals.window_fill = theme::SURFACE;
    visuals.window_stroke = Stroke::new(1.0, theme::LINE_STRONG);
    visuals.override_text_color = Some(theme::TEXT);
    visuals.selection.bg_fill = theme::ACCENT_DEEP;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, theme::LINE);
    visuals.widgets.inactive.weak_bg_fill = theme::SURFACE_RAISED;
    visuals.widgets.hovered.weak_bg_fill = theme::LINE_STRONG;
    ctx.set_visuals(visuals);
}

/// A panel: the surface, a thin line, round corners.
pub fn card_frame() -> Frame {
    Frame::NONE
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::LINE))
        .corner_radius(CornerRadius::same(CARD_RADIUS))
        .inner_margin(Margin::same(PAGE_MARGIN))
}

/// What goes inside a panel: a raised tile.
pub fn tile_frame() -> Frame {
    Frame::NONE
        .fill(theme::SURFACE_RAISED)
        .corner_radius(CornerRadius::same(TILE_RADIUS))
        .inner_margin(Margin::same(12))
}

/// The space around the window's edges.
pub fn page_frame() -> Frame {
    Frame::NONE
        .fill(theme::BACKGROUND)
        .inner_margin(Margin::symmetric(PAGE_MARGIN, 6))
}

/// A word, as a label that wraps.
pub fn text(
    ui: &mut egui::Ui,
    words: impl Into<String>,
    size: f32,
    weight: Weight,
    color: egui::Color32,
) {
    ui.label(
        egui::RichText::new(words)
            .font(font(size, weight))
            .color(color),
    );
}

fn font_definitions() -> FontDefinitions {
    let mut definitions = FontDefinitions::default();
    let fallbacks = definitions
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut faces = Vec::new();
    if let Some(bytes) = system_fonts::helvetica_neue() {
        for (name, index) in [
            ("regular", REGULAR_FACE),
            ("medium", MEDIUM_FACE),
            ("bold", BOLD_FACE),
        ] {
            let blob: Arc<dyn AsRef<[u8]> + Send + Sync> = bytes.clone();
            definitions
                .font_data
                .insert(name.to_string(), Arc::new(FontData::from_blob(blob, index)));
            faces.push(name);
        }
    }
    let family_of = |face: &str| -> Vec<String> {
        let mut family: Vec<String> = faces
            .iter()
            .filter(|name| **name == face)
            .map(|name| (*name).to_string())
            .collect();
        family.extend(fallbacks.iter().cloned());
        family
    };
    definitions
        .families
        .insert(FontFamily::Proportional, family_of("regular"));
    definitions
        .families
        .insert(FontFamily::Name(MEDIUM_FAMILY.into()), family_of("medium"));
    definitions
        .families
        .insert(FontFamily::Name(BOLD_FAMILY.into()), family_of("bold"));
    definitions
}
