//! What one frame needs: the data to show, read-only, the icons it loads, and the actions the
//! panels report back.

use super::{
    icons::IconSet,
    rows::{Row, RowTarget},
    ui_action::UiAction,
};
use crate::domain::{
    app_group::{AppGroup, SortKey},
    explanation::{Explanation, explain_app, explain_process},
    snapshot::Snapshot,
};

pub struct Screen<'a> {
    pub snapshot: &'a Snapshot,
    pub rows: &'a [Row],
    pub selected: usize,
    pub sort: SortKey,
    pub icons: &'a mut IconSet,
    /// Set when the selection moved with the keyboard, so the list scrolls to it.
    pub should_scroll_to_selected: bool,
    pub actions: Vec<UiAction>,
}

/// The selected row, explained: its title, what it belongs to, and its explanation.
pub struct SelectedRow<'a> {
    pub title: &'a str,
    pub app: &'a AppGroup,
    pub is_process: bool,
    pub is_measured: bool,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
    pub explanation: Explanation,
}

impl<'a> Screen<'a> {
    /// Borrows only the snapshot, so the icons can still be drawn while it is held.
    pub fn selected_row(&self) -> Option<SelectedRow<'a>> {
        let snapshot: &'a Snapshot = self.snapshot;
        let row = self.rows.get(self.selected)?;
        Some(match row.target {
            RowTarget::App(app_index) => {
                let app = &snapshot.apps[app_index];
                SelectedRow {
                    title: &app.name,
                    app,
                    is_process: false,
                    is_measured: app.is_measured(),
                    memory_bytes: app.memory_bytes(),
                    cpu_percent: app.cpu_percent(),
                    explanation: explain_app(app),
                }
            }
            RowTarget::Process { app, process } => {
                let app = &snapshot.apps[app];
                let process = &app.processes[process];
                SelectedRow {
                    title: &process.name,
                    app,
                    is_process: true,
                    is_measured: process.is_measured,
                    memory_bytes: process.memory_bytes,
                    cpu_percent: process.cpu_percent,
                    explanation: explain_process(process, &app.kind),
                }
            }
        })
    }

    /// The heaviest app, for scaling every RAM bar against it.
    pub fn max_memory_bytes(&self) -> u64 {
        self.snapshot
            .apps
            .iter()
            .map(AppGroup::memory_bytes)
            .max()
            .unwrap_or(1)
            .max(1)
    }
}
