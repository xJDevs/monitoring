//! What each key asks for.

use eframe::egui::{Context, Event, Key};

use super::{layout_choice::LayoutChoice, ui_action::UiAction};
use crate::domain::app_group::SortKey;

pub fn read_keys(ctx: &Context, is_help_open: bool) -> Vec<UiAction> {
    ctx.input(|input| {
        let typed = |character: &str| {
            input
                .events
                .iter()
                .any(|event| matches!(event, Event::Text(text) if text == character))
        };
        let mut actions = Vec::new();
        if is_help_open {
            if input.key_pressed(Key::Escape) || typed("?") {
                actions.push(UiAction::CloseHelp);
            }
            return actions;
        }
        let pressed_keys = [
            (Key::ArrowDown, UiAction::MoveSelection(1)),
            (Key::ArrowUp, UiAction::MoveSelection(-1)),
            (Key::Enter, UiAction::ToggleExpanded),
            (Key::Escape, UiAction::Collapse),
        ];
        for (key, action) in pressed_keys {
            if input.key_pressed(key) {
                actions.push(action);
            }
        }
        let typed_keys = [
            ("j", UiAction::MoveSelection(1)),
            ("k", UiAction::MoveSelection(-1)),
            ("m", UiAction::Sort(SortKey::Memory)),
            ("p", UiAction::Sort(SortKey::Cpu)),
            ("?", UiAction::ToggleHelp),
            ("c", UiAction::CloseSelected { is_forced: false }),
            ("F", UiAction::CloseSelected { is_forced: true }),
        ];
        for (character, action) in typed_keys {
            if typed(character) {
                actions.push(action);
            }
        }
        for event in &input.events {
            if let Event::Text(text) = event
                && let Some(layout) = LayoutChoice::from_key(text)
            {
                actions.push(UiAction::SetLayout(layout));
            }
        }
        actions
    })
}
