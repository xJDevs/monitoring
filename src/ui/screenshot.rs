//! `--screenshot <path>`: the window takes a picture of itself once the bars have settled, saves it
//! as PNG and closes. For the README's capture, always with `--demo`: nothing real of the Mac.

use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use eframe::egui::{ColorImage, Context, ViewportCommand};

/// Long enough for the icons to load and the bars to finish growing.
const SETTLE_TIME: Duration = Duration::from_secs(3);
const POLL_INTERVAL: Duration = Duration::from_millis(100);

pub struct ScreenshotJob {
    path: PathBuf,
    started: Instant,
    is_requested: bool,
    is_saved: Arc<AtomicBool>,
}

impl ScreenshotJob {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            started: Instant::now(),
            is_requested: false,
            is_saved: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn step(&mut self, ctx: &Context) {
        if self.is_saved.load(Ordering::SeqCst) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        if !self.is_requested && self.started.elapsed() >= SETTLE_TIME {
            self.is_requested = true;
            let path = self.path.clone();
            let is_saved = Arc::clone(&self.is_saved);
            ctx.request_screenshot(move |image| {
                if save_png(&path, &image).is_ok() {
                    is_saved.store(true, Ordering::SeqCst);
                }
            });
        }
        // A covered or minimized window gets no frames from macOS, and the capture would never come.
        ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint_after(POLL_INTERVAL);
    }
}

fn save_png(path: &PathBuf, image: &ColorImage) -> image::ImageResult<()> {
    let bytes: Vec<u8> = image
        .pixels()
        .iter()
        .flat_map(|pixel| pixel.to_srgba_unmultiplied())
        .collect();
    let [width, height] = image.resolution();
    image::save_buffer(
        path,
        &bytes,
        width as u32,
        height as u32,
        image::ExtendedColorType::Rgba8,
    )
}
