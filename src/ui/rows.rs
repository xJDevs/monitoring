//! The rows of the list: one per app, plus the processes of the app that is open.

use crate::domain::snapshot::Snapshot;

/// What a row is, by name, so the selection survives a refresh or a new order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowKey {
    App(String),
    Process { app: String, pid: u32 },
}

/// Where a row's data is in the snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowTarget {
    App(usize),
    Process { app: usize, process: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub key: RowKey,
    pub target: RowTarget,
}

pub fn build_rows(snapshot: &Snapshot, expanded_app: Option<&str>) -> Vec<Row> {
    let mut rows = Vec::new();
    for (app_index, app) in snapshot.apps.iter().enumerate() {
        rows.push(Row {
            key: RowKey::App(app.name.clone()),
            target: RowTarget::App(app_index),
        });
        if expanded_app != Some(app.name.as_str()) {
            continue;
        }
        for (process_index, process) in app.processes.iter().enumerate() {
            rows.push(Row {
                key: RowKey::Process {
                    app: app.name.clone(),
                    pid: process.pid,
                },
                target: RowTarget::Process {
                    app: app_index,
                    process: process_index,
                },
            });
        }
    }
    rows
}
