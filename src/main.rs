//! Picks what to run: the terminal app, its demo or the MCP server. Nothing else lives here.

mod theme;
mod tui;

fn main() -> anyhow::Result<()> {
    ratatui::run(tui::app::run)
}
