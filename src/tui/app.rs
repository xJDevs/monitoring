//! The main loop: draw, read a key, repeat until `q`.

use crossterm::event::{self, KeyCode};
use ratatui::{
    DefaultTerminal, Frame,
    layout::Alignment,
    style::Style,
    widgets::{Block, Paragraph},
};

use crate::theme;

pub fn run(terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
    loop {
        terminal.draw(draw)?;
        if let event::Event::Key(key) = event::read()?
            && key.is_press()
            && key.code == KeyCode::Char('q')
        {
            return Ok(());
        }
    }
}

fn draw(frame: &mut Frame) {
    let background = Block::default().style(Style::default().bg(theme::BACKGROUND));
    let hint = Paragraph::new("monitoring · q para salir")
        .style(Style::default().fg(theme::TEXT_MUTED))
        .alignment(Alignment::Center)
        .block(background);
    frame.render_widget(hint, frame.area());
}
