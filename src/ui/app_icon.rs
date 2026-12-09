//! The app's icon in the Dock when monitoring opens from a terminal. `Monitoring.app` brings its
//! own `.icns`, made from the same picture by `scripts/bundle.sh`.

use std::sync::Arc;

use eframe::egui::IconData;

const APP_ICON_PNG: &[u8] = include_bytes!("../../assets/app-icon.png");

/// `None` only if the picture cannot be read: then macOS shows its generic icon.
pub fn app_icon() -> Option<Arc<IconData>> {
    let image = image::load_from_memory_with_format(APP_ICON_PNG, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let (width, height) = image.dimensions();
    Some(Arc::new(IconData {
        rgba: image.into_raw(),
        width,
        height,
    }))
}
