//! Picks what to run: the window, its demo or the MCP server. Nothing else lives here.

mod config;
mod domain;
mod mcp;
mod system;
mod theme;
mod ui;

use std::path::PathBuf;

fn main() -> anyhow::Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.first().is_some_and(|command| command == "mcp") {
        return mcp::run();
    }
    let is_demo = arguments.iter().any(|argument| argument == "--demo");
    let screenshot_path = value_after(&arguments, "--screenshot").map(PathBuf::from);
    ui::app::run(ui::app::LaunchOptions {
        is_demo,
        screenshot_path,
    })
}

/// The argument that follows `flag`: `--screenshot captura.png` gives `captura.png`.
fn value_after<'a>(arguments: &'a [String], flag: &str) -> Option<&'a String> {
    let index = arguments.iter().position(|argument| argument == flag)?;
    arguments.get(index + 1)
}
