//! A reading of the Mac for each call. The processor is measured since the reading before: if that
//! one is old (or there is none), it reads twice, a second apart, so it never says 0 %.

use std::time::{Duration, Instant};

use crate::{
    domain::{
        app_group::{SortKey, sort_apps},
        snapshot::Snapshot,
    },
    system::mac_reader::MacReader,
};

const STALE_AFTER: Duration = Duration::from_secs(10);
const SECOND_READING_AFTER: Duration = Duration::from_secs(1);

pub struct FreshSnapshot {
    reader: MacReader,
    last_read_at: Option<Instant>,
}

impl FreshSnapshot {
    pub fn new() -> Self {
        Self {
            reader: MacReader::new(),
            last_read_at: None,
        }
    }

    /// Blocks up to a second: call it off the async runtime.
    pub fn read(&mut self) -> Snapshot {
        if self
            .last_read_at
            .is_none_or(|read_at| read_at.elapsed() > STALE_AFTER)
        {
            self.reader.read();
            std::thread::sleep(SECOND_READING_AFTER);
        }
        self.last_read_at = Some(Instant::now());
        let mut snapshot = Snapshot::from_reading(self.reader.read());
        sort_apps(&mut snapshot.apps, SortKey::Memory);
        snapshot
    }
}
