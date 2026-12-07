//! Picks what to run: the terminal app, its demo or the MCP server. Nothing else lives here.

mod domain;
mod system;
mod theme;
mod tui;

fn main() -> anyhow::Result<()> {
    let is_demo = std::env::args()
        .skip(1)
        .any(|argument| argument == "--demo");
    if !is_demo {
        anyhow::bail!("todavía no lee la Mac: prueba `monitoring --demo`");
    }
    ratatui::run(tui::app::run)
}
