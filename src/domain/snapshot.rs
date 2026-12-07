//! Everything the screen and the agents see at one moment.

use super::{app_group::AppGroup, status_light::StatusLight};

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
