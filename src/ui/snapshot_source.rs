//! Where the snapshots come from: the invented Mac of `--demo`, or this Mac read every 2 s.

use std::{
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};

use eframe::egui::Context;

use crate::{
    domain::{demo_snapshot::demo_snapshot, snapshot::Snapshot},
    system::live_feed::{self, REFRESH_INTERVAL},
};

/// How long the window waits for the first reading before giving up.
const FIRST_READING_TIMEOUT: Duration = Duration::from_secs(10);

pub enum SnapshotSource {
    Demo { tick: u64, next_refresh: Instant },
    Live { receiver: Receiver<Snapshot> },
}

impl SnapshotSource {
    pub fn demo() -> (Self, Snapshot) {
        let source = Self::Demo {
            tick: 0,
            next_refresh: Instant::now() + REFRESH_INTERVAL,
        };
        (source, demo_snapshot(0))
    }

    /// Starts reading this Mac and waits for the first snapshot.
    pub fn live(window: Context) -> anyhow::Result<(Self, Snapshot)> {
        let receiver = live_feed::start(window)?;
        let first = receiver
            .recv_timeout(FIRST_READING_TIMEOUT)
            .map_err(|error| anyhow::anyhow!("no se pudo leer la Mac: {error}"))?;
        Ok((Self::Live { receiver }, first))
    }

    /// The newest snapshot, if there is one the window has not seen.
    pub fn poll(&mut self) -> Option<Snapshot> {
        match self {
            Self::Demo { tick, next_refresh } => {
                if Instant::now() < *next_refresh {
                    return None;
                }
                *tick += 1;
                *next_refresh = Instant::now() + REFRESH_INTERVAL;
                Some(demo_snapshot(*tick))
            }
            Self::Live { receiver } => receiver.try_iter().last(),
        }
    }

    pub fn is_demo(&self) -> bool {
        matches!(self, Self::Demo { .. })
    }
}
