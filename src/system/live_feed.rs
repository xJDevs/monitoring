//! Reads the Mac every 2 s in its own thread, so the window never waits for it, and wakes the
//! window up with each new snapshot.

use std::{
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

use eframe::egui::Context;

use super::mac_reader::MacReader;
use crate::domain::snapshot::Snapshot;

pub const REFRESH_INTERVAL: Duration = Duration::from_secs(2);

/// Starts reading. The thread ends by itself when the window closes and drops the receiver.
pub fn start(window: Context) -> anyhow::Result<Receiver<Snapshot>> {
    let mut reader = MacReader::new()?;
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name("mac-reader".to_string())
        .spawn(move || {
            loop {
                let snapshot = Snapshot::from_reading(reader.read());
                if sender.send(snapshot).is_err() {
                    break;
                }
                window.request_repaint();
                thread::sleep(REFRESH_INTERVAL);
            }
        })?;
    Ok(receiver)
}
