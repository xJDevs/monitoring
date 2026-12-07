//! The app icons, as textures: the real icon of each `.app`, sharp at any size. What has no `.app`
//! gets a text icon for its group; an app without an icon gets its initial.

use std::collections::HashMap;

use eframe::egui::{
    Align2, ColorImage, Context, Rect, TextureFilter, TextureHandle, TextureOptions, Ui, pos2,
};
use image::ImageReader;

use super::style::{Weight, font};
use crate::{
    domain::app_group::{AppGroup, AppKind},
    system::icon_cache,
    theme,
};

const SYSTEM_ICON: &str = "⌘";
const PROJECT_ICON: &str = ">_";
const OWNERLESS_ICON: &str = "?";

#[derive(Default)]
pub struct IconSet {
    textures: HashMap<String, Option<TextureHandle>>,
}

impl IconSet {
    pub fn paint(&mut self, ui: &Ui, rect: Rect, app: &AppGroup) {
        match &app.kind {
            AppKind::Bundle { bundle_path } => {
                let texture = self
                    .textures
                    .entry(bundle_path.clone())
                    .or_insert_with(|| load_texture(ui.ctx(), bundle_path));
                match texture {
                    Some(texture) => {
                        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                        ui.painter()
                            .image(texture.id(), rect, whole, theme::IMAGE_TINT);
                    }
                    None => paint_badge(ui, rect, &initial(&app.name), theme::ACCENT_DEEP),
                }
            }
            AppKind::System => paint_badge(ui, rect, SYSTEM_ICON, theme::LINE_STRONG),
            AppKind::Project { .. } => paint_badge(ui, rect, PROJECT_ICON, theme::ACCENT_DEEP),
            AppKind::Ownerless { .. } => paint_badge(ui, rect, OWNERLESS_ICON, theme::WARNING),
            AppKind::Loose => paint_badge(ui, rect, &initial(&app.name), theme::LINE_STRONG),
        }
    }
}

fn load_texture(ctx: &Context, bundle_path: &str) -> Option<TextureHandle> {
    let png = icon_cache::icon_png(bundle_path)?;
    let pixels = ImageReader::open(png).ok()?.decode().ok()?.to_rgba8();
    let size = [pixels.width() as usize, pixels.height() as usize];
    let image = ColorImage::from_rgba_unmultiplied(size, pixels.as_raw());
    let options = TextureOptions {
        mipmap_mode: Some(TextureFilter::Linear),
        ..TextureOptions::LINEAR
    };
    Some(ctx.load_texture(bundle_path, image, options))
}

fn initial(name: &str) -> String {
    name.chars()
        .next()
        .map(|letter| letter.to_uppercase().collect())
        .unwrap_or_default()
}

/// A rounded square with a glyph in the middle, about the size of an app icon's own square.
fn paint_badge(ui: &Ui, rect: Rect, glyph: &str, background: eframe::egui::Color32) {
    let square = rect.shrink(rect.width() * 0.08);
    ui.painter()
        .rect_filled(square, square.width() * 0.22, background);
    let size = square.height()
        * if glyph.chars().count() > 1 {
            0.42
        } else {
            0.55
        };
    ui.painter().text(
        square.center(),
        Align2::CENTER_CENTER,
        glyph,
        font(size, Weight::Bold),
        theme::TEXT,
    );
}
