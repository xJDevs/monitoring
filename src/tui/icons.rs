//! The app icons on screen. `ratatui-image` picks the terminal's image protocol (iTerm2's in Warp)
//! and falls back to colored half blocks. What has no `.app` gets a text icon for its group.

use std::collections::HashMap;

use image::{DynamicImage, ImageReader, imageops::FilterType};
use ratatui::{
    Frame,
    layout::{Alignment, Rect, Size},
    style::{Modifier, Style},
    widgets::Paragraph,
};
use ratatui_image::{Image, Resize, picker::Picker, protocol::Protocol};

use crate::{
    domain::app_group::{AppGroup, AppKind},
    system::icon_cache,
    theme,
};

const SYSTEM_ICON: &str = "⌘";
const DEVELOPER_ICON: &str = ">_";

pub struct IconSet {
    picker: Picker,
    images: HashMap<String, Option<DynamicImage>>,
    /// One protocol per app and size, built once: re-encoding every frame would flicker.
    protocols: HashMap<(String, u16, u16), Option<Protocol>>,
}

impl IconSet {
    pub fn new(mut picker: Picker) -> Self {
        picker.set_background_color(Some(image::Rgba(theme::ICON_BACKGROUND_RGBA)));
        Self {
            picker,
            images: HashMap::new(),
            protocols: HashMap::new(),
        }
    }

    pub fn draw(&mut self, frame: &mut Frame, area: Rect, app: &AppGroup) {
        match &app.kind {
            AppKind::Bundle { bundle_path } => match self.protocol(bundle_path, area) {
                Some(protocol) => frame.render_widget(Image::new(protocol), area),
                None => draw_text_icon(frame, area, &initial(&app.name), theme::ACCENT_DEEP),
            },
            AppKind::System => draw_text_icon(frame, area, SYSTEM_ICON, theme::LINE_STRONG),
            AppKind::Developer => draw_text_icon(frame, area, DEVELOPER_ICON, theme::LINE_STRONG),
        }
    }

    fn protocol(&mut self, bundle_path: &str, area: Rect) -> Option<&Protocol> {
        let image = self
            .images
            .entry(bundle_path.to_string())
            .or_insert_with(|| load_image(bundle_path))
            .as_ref()?;
        let picker = &self.picker;
        self.protocols
            .entry((bundle_path.to_string(), area.width, area.height))
            .or_insert_with(|| {
                let size = Size::new(area.width, area.height);
                let resize = Resize::Scale(Some(FilterType::Lanczos3));
                picker.new_protocol(image.clone(), size, resize).ok()
            })
            .as_ref()
    }
}

fn load_image(bundle_path: &str) -> Option<DynamicImage> {
    let png = icon_cache::icon_png(bundle_path)?;
    ImageReader::open(png).ok()?.decode().ok()
}

fn initial(name: &str) -> String {
    name.chars()
        .next()
        .map(|letter| letter.to_uppercase().collect())
        .unwrap_or_default()
}

fn draw_text_icon(frame: &mut Frame, area: Rect, text: &str, background: ratatui::style::Color) {
    let style = Style::new()
        .fg(theme::TEXT)
        .bg(background)
        .add_modifier(Modifier::BOLD);
    let vertical_middle = Rect {
        y: area.y + area.height / 2,
        height: 1,
        ..area
    };
    frame.render_widget(Paragraph::new("").style(style), area);
    frame.render_widget(
        Paragraph::new(text)
            .style(style)
            .alignment(Alignment::Center),
        vertical_middle,
    );
}
