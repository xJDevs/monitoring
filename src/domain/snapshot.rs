//! Everything the screen and the agents see at one moment.

use super::{
    app_group::{AppGroup, ProcessSample},
    grouping::group_processes,
    status_light::{MemoryPressure, StatusLight, status_light},
};

#[derive(Debug, Clone, PartialEq)]
pub struct MemoryUsage {
    pub used_bytes: u64,
    pub total_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub status: StatusLight,
    pub memory: MemoryUsage,
    pub cpu_percent: f32,
    pub apps: Vec<AppGroup>,
}

/// What macOS says at one moment, before it is grouped and judged.
pub struct MacReading {
    pub processes: Vec<ProcessSample>,
    pub memory: MemoryUsage,
    pub cpu_percent: f32,
    pub pressure: MemoryPressure,
    pub is_cpu_sustained_high: bool,
}

impl Snapshot {
    /// Groups the processes (spec B) and turns on the status light (spec A).
    pub fn from_reading(reading: MacReading) -> Self {
        let apps = group_processes(reading.processes);
        Self {
            status: status_light(reading.pressure, reading.is_cpu_sustained_high, &apps),
            memory: reading.memory,
            cpu_percent: reading.cpu_percent,
            apps,
        }
    }
}
