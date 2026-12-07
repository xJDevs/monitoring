//! The frame of every panel: rounded borders, the surface color, the title in the border.

use ratatui::{
    style::Style,
    text::Line,
    widgets::{Block, BorderType},
};

use crate::theme;

pub fn panel(title: &str) -> Block<'static> {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme::LINE))
        .style(Style::new().bg(theme::SURFACE).fg(theme::TEXT));
    if title.is_empty() {
        return block;
    }
    block.title(Line::styled(
        format!(" {title} "),
        Style::new().fg(theme::TEXT_MUTED),
    ))
}

/// The same frame, lit: the selected card.
pub fn focused_panel(title: &str) -> Block<'static> {
    panel(title).border_style(Style::new().fg(theme::ACCENT))
}
