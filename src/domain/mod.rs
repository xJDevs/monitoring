//! The rules of monitoring, apart from everything else: data in, data out. No `sysinfo`, no
//! `ratatui`, no `rmcp`, no file system. The terminal app and the MCP server call the same code.

pub mod app_group;
pub mod demo_snapshot;
pub mod explanation;
pub mod format;
pub mod known_processes;
pub mod snapshot;
pub mod status_light;
