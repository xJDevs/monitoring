//! The last line: the layouts, the keys and what the agent did last.

use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use super::layout_choice::LayoutChoice;
use crate::theme;

/// The hints shrink before they cover the agent's last action.
const FULL_HINTS: &str = "   ↑↓ Enter · m p ordenar · ? ayuda · q salir";
const SHORT_HINTS: &str = "   ? ayuda · q salir";

pub fn draw(frame: &mut Frame, area: Rect, layout: LayoutChoice, last_action: Option<&str>) {
    let muted = Style::new().fg(theme::TEXT_MUTED);
    let mut spans = Vec::new();
    for choice in LayoutChoice::ALL {
        let text = format!(" {} {} ", choice.key(), choice.label());
        let style = if choice == layout {
            Style::new()
                .fg(theme::TEXT)
                .bg(theme::ACCENT_DEEP)
                .add_modifier(Modifier::BOLD)
        } else {
            muted
        };
        spans.push(Span::styled(text, style));
    }
    let action_width = last_action.map_or(0, |action| action.chars().count() + 2);
    let used = spans.iter().map(Span::width).sum::<usize>() + action_width;
    let hints = if used + FULL_HINTS.chars().count() <= usize::from(area.width) {
        FULL_HINTS
    } else {
        SHORT_HINTS
    };
    spans.push(Span::styled(hints, muted));
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
    if let Some(action) = last_action {
        let action = Paragraph::new(format!("{action} "))
            .style(muted)
            .alignment(Alignment::Right);
        frame.render_widget(action, area);
    }
}
