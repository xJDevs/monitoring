//! What each key does.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{app::App, layout_choice::LayoutChoice};
use crate::domain::app_group::SortKey;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOutcome {
    Continue,
    Quit,
}

pub fn handle_key(app: &mut App, key: KeyEvent) -> KeyOutcome {
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
        return KeyOutcome::Quit;
    }
    if app.is_help_open {
        if matches!(key.code, KeyCode::Esc | KeyCode::Char('?' | 'q')) {
            app.is_help_open = false;
        }
        return KeyOutcome::Continue;
    }
    match key.code {
        KeyCode::Char('q') => return KeyOutcome::Quit,
        KeyCode::Up | KeyCode::Char('k') => app.move_selection(-1),
        KeyCode::Down | KeyCode::Char('j') => app.move_selection(1),
        KeyCode::Enter => app.toggle_expanded(),
        KeyCode::Esc => app.collapse(),
        KeyCode::Char('m') => app.set_sort(SortKey::Memory),
        KeyCode::Char('p') => app.set_sort(SortKey::Cpu),
        KeyCode::Char('?') => app.is_help_open = true,
        KeyCode::Char(other) => {
            if let Some(layout) = LayoutChoice::from_key(other) {
                app.layout = layout;
            }
        }
        _ => {}
    }
    KeyOutcome::Continue
}
