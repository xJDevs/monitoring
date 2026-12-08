//! What a key or a click asks for. Panels only report it; the app applies it after the frame.

use super::rows::RowKey;
use crate::domain::app_group::SortKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    MoveSelection(isize),
    Select(RowKey),
    /// Opens the selected app to show its processes, or closes it.
    ToggleExpanded,
    Collapse,
    Sort(SortKey),
    ToggleHelp,
    CloseHelp,
    /// `c` closes like Cmd+Q; `F` forces.
    CloseSelected {
        is_forced: bool,
    },
    /// `s` in the force question: yes, force it.
    ConfirmForce,
    CancelForce,
}
