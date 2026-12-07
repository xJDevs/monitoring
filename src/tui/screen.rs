//! What one frame needs: the data to show, read-only, and the bars and icons it moves or loads.

use super::{bar_animation::BarAnimation, icons::IconSet, rows::Row};
use crate::domain::{app_group::SortKey, snapshot::Snapshot};

pub struct Screen<'a> {
    pub snapshot: &'a Snapshot,
    pub rows: &'a [Row],
    pub selected: usize,
    pub sort: SortKey,
    pub bars: &'a mut BarAnimation,
    pub icons: &'a mut IconSet,
}
