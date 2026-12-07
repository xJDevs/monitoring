//! Picks what to run: the window, its demo or the MCP server. Nothing else lives here.

mod domain;
mod system;
mod theme;
mod ui;

use std::path::PathBuf;

fn main() -> anyhow::Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let is_demo = arguments.iter().any(|argument| argument == "--demo");
    if !is_demo {
        anyhow::bail!("todavía no lee la Mac: prueba `monitoring --demo`");
    }
    let screenshot_path = value_after(&arguments, "--screenshot").map(PathBuf::from);
    let layout = value_after(&arguments, "--layout").cloned();
    ui::app::run(ui::app::LaunchOptions {
        is_demo,
        layout,
        screenshot_path,
    })
}

/// The argument that follows `flag`: `--screenshot captura.png` gives `captura.png`.
fn value_after<'a>(arguments: &'a [String], flag: &str) -> Option<&'a String> {
    let index = arguments.iter().position(|argument| argument == flag)?;
    arguments.get(index + 1)
}
