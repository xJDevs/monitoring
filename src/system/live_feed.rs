//! Reads the Mac in its own thread, so the window never waits for it, and wakes the window up with
//! each new snapshot. How often depends on whether you are looking: every 2 s with the window in
//! front, every 5 s behind other apps, and not at all while it is hidden.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};

use eframe::egui::Context;

use super::mac_reader::MacReader;
use crate::domain::snapshot::Snapshot;

pub const FRONT_INTERVAL: Duration = Duration::from_secs(2);
const BEHIND_INTERVAL: Duration = Duration::from_secs(5);
/// The processor numbers need two readings; the second comes soon so they show up right away.
const SECOND_READING_AFTER: Duration = Duration::from_secs(1);
/// How often the thread checks whether it is time to read: cheap, and quick to notice the window.
const CHECK_INTERVAL: Duration = Duration::from_millis(250);

/// What the window tells the reading thread, frame by frame.
#[derive(Debug, Default)]
pub struct WindowSignals {
    frame_count: AtomicU64,
    is_in_front: AtomicBool,
}

impl WindowSignals {
    /// Called on every frame the window draws. macOS does not run frames for a hidden window.
    pub fn note_frame(&self, is_in_front: bool) {
        self.frame_count.fetch_add(1, Ordering::Relaxed);
        self.is_in_front.store(is_in_front, Ordering::Relaxed);
    }

    fn interval(&self) -> Duration {
        if self.is_in_front.load(Ordering::Relaxed) {
            FRONT_INTERVAL
        } else {
            BEHIND_INTERVAL
        }
    }
}

/// Starts reading. The thread ends by itself when the window closes and drops the receiver.
pub fn start(window: Context, signals: Arc<WindowSignals>) -> anyhow::Result<Receiver<Snapshot>> {
    let mut reader = MacReader::new();
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name("mac-reader".to_string())
        .spawn(move || {
            let mut is_first_reading = true;
            loop {
                let snapshot = Snapshot::from_reading(reader.read());
                // Counted before sending: the frame that draws this reading must count as new.
                let frames_at_reading = signals.frame_count.load(Ordering::Relaxed);
                if sender.send(snapshot).is_err() {
                    break;
                }
                window.request_repaint();
                let interval = is_first_reading.then_some(SECOND_READING_AFTER);
                is_first_reading = false;
                wait_for_next_reading(&signals, frames_at_reading, interval);
            }
        })?;
    Ok(receiver)
}

/// Waits until the interval has passed and the window drew since the last reading: a window that
/// did not draw is hidden, and nobody would see a new reading.
fn wait_for_next_reading(
    signals: &WindowSignals,
    frames_at_reading: u64,
    interval: Option<Duration>,
) {
    let read_at = Instant::now();
    loop {
        thread::sleep(CHECK_INTERVAL);
        let has_window_drawn = signals.frame_count.load(Ordering::Relaxed) != frames_at_reading;
        let interval = interval.unwrap_or_else(|| signals.interval());
        if has_window_drawn && read_at.elapsed() >= interval {
            return;
        }
    }
}
