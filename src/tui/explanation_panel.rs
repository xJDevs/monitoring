//! The explanation (spec C): what the selected row is, whether it can be closed and what happens.

use ratatui::{
    Frame,
    layout::{Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

use super::panel::panel;
use crate::{domain::explanation::Explanation, theme};

pub fn draw(frame: &mut Frame, area: Rect, title: &str, explanation: &Explanation) {
    let block = panel(title).style(Style::new().bg(theme::SURFACE_RAISED));
    let inner = block.inner(area).inner(Margin::new(1, 0));
    frame.render_widget(block, area);
    let mut lines = vec![Line::styled(
        explanation.what_it_is.clone(),
        Style::new().fg(theme::TEXT),
    )];
    let verdict = match explanation.can_close {
        Some(true) => Some(Span::styled(
            "✓ Se puede cerrar",
            Style::new().fg(theme::OK),
        )),
        Some(false) => Some(Span::styled(
            "✕ No lo cierres",
            Style::new().fg(theme::DANGER_TEXT),
        )),
        None => None,
    };
    let mut consequence = Vec::new();
    if let Some(verdict) = verdict {
        consequence.push(verdict.patch_style(Style::new().add_modifier(Modifier::BOLD)));
    }
    if let Some(if_closed) = &explanation.if_closed {
        if !consequence.is_empty() {
            consequence.push(Span::styled(" · ", Style::new().fg(theme::TEXT_MUTED)));
        }
        consequence.push(Span::styled(
            if_closed.clone(),
            Style::new().fg(theme::TEXT_MUTED),
        ));
    }
    if !consequence.is_empty() {
        lines.push(Line::from(consequence));
    }
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
}
