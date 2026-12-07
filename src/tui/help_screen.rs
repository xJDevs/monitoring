//! `?`: the keys. It always ends with Johel's signature, in the muted color.

use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph},
};

use super::panel::panel;
use crate::theme;

const KEYS: &[(&str, &str)] = &[
    ("↑ ↓  j k", "moverse"),
    ("Enter", "abrir o cerrar una app"),
    ("Esc", "volver"),
    ("m", "ordenar por RAM"),
    ("p", "ordenar por CPU"),
    ("1 2 3", "cambiar de layout"),
    ("?", "esta ayuda"),
    ("q", "salir"),
];
const SIGNATURE: &str = "made with ♥ by @johelgr";

pub fn draw(frame: &mut Frame, area: Rect) {
    let height = KEYS.len() as u16 + 6;
    let [vertical] = Layout::vertical([Constraint::Length(height)])
        .flex(Flex::Center)
        .areas(area);
    let [help_area] = Layout::horizontal([Constraint::Length(44)])
        .flex(Flex::Center)
        .areas(vertical);
    frame.render_widget(Clear, help_area);
    let block = panel("Teclas").border_style(Style::new().fg(theme::ACCENT));
    let inner = block.inner(help_area).inner(Margin::new(2, 1));
    frame.render_widget(block, help_area);
    let key_style = Style::new().fg(theme::ACCENT).add_modifier(Modifier::BOLD);
    let mut lines: Vec<Line> = KEYS
        .iter()
        .map(|(key, action)| {
            Line::from(vec![
                Span::styled(format!("{key:<11}"), key_style),
                Span::styled(*action, Style::new().fg(theme::TEXT)),
            ])
        })
        .collect();
    lines.push(Line::from(""));
    lines.push(Line::styled(SIGNATURE, Style::new().fg(theme::TEXT_MUTED)));
    frame.render_widget(Paragraph::new(lines), inner);
}
