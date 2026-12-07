//! The rules of monitoring, apart from everything else: data in, data out. No `sysinfo`, no
//! `egui`, no `rmcp`, no file system. The window and the MCP server call the same code.

pub mod agent;
pub mod app_group;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "la fase 4 lo llama con el procesador de verdad")
)]
pub mod cpu_watch;
pub mod demo_snapshot;
pub mod explanation;
pub mod format;
pub mod grouping;
#[cfg(test)]
mod grouping_tests;
pub mod known_processes;
pub mod protection;
pub mod snapshot;
pub mod status_light;
#[cfg(test)]
mod status_light_tests;
#[cfg(test)]
mod test_processes;
