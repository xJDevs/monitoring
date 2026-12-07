//! One frame: the background, the chosen layout, the footer and, over everything, the help.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::Block,
};

use super::{
    app::App,
    app_cards::{self, CARD_COUNT, CARD_HEIGHT},
    app_list, explanation_panel, footer, help_screen,
    layout_choice::LayoutChoice,
    rows::{Row, RowTarget},
    screen::Screen,
    status_panel,
};
use crate::{
    domain::{
        explanation::{Explanation, explain_app, explain_process},
        snapshot::Snapshot,
    },
    theme,
};

const EXPLANATION_HEIGHT: u16 = 4;

pub fn draw(frame: &mut Frame, app: &mut App) {
    frame.render_widget(
        Block::new().style(Style::new().bg(theme::BACKGROUND)),
        frame.area(),
    );
    let [body, footer_area] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(frame.area());
    let rows = app.rows();
    let selected = app.selected_index(&rows);
    let layout = app.layout;
    if let Some(row) = rows.get(selected) {
        let (title, explanation) = explain(&app.snapshot, row);
        let mut screen = Screen {
            snapshot: &app.snapshot,
            rows: &rows,
            selected,
            sort: app.sort,
            bars: &mut app.bars,
            icons: &mut app.icons,
        };
        let explained = (title.as_str(), &explanation);
        match layout {
            LayoutChoice::Banner => draw_banner_layout(frame, body, &mut screen, explained),
            LayoutChoice::Split => draw_split_layout(frame, body, &mut screen, explained),
            LayoutChoice::Cards => draw_cards_layout(frame, body, &mut screen, explained),
        }
    }
    footer::draw(frame, footer_area, layout, app.last_action.as_deref());
    if app.is_help_open {
        help_screen::draw(frame, frame.area());
    }
}

/// Layout 1: the status light big on top, the list in the middle, the explanation below.
fn draw_banner_layout(
    frame: &mut Frame,
    area: Rect,
    screen: &mut Screen,
    explained: (&str, &Explanation),
) {
    let [banner_area, list_area, explanation_area] = Layout::vertical([
        Constraint::Length(6),
        Constraint::Fill(1),
        Constraint::Length(EXPLANATION_HEIGHT),
    ])
    .areas(area);
    status_panel::draw_banner(frame, banner_area, screen);
    let all_rows: Vec<usize> = (0..screen.rows.len()).collect();
    app_list::draw(frame, list_area, screen, &all_rows, "Apps");
    explanation_panel::draw(frame, explanation_area, explained.0, explained.1);
}

/// Layout 2: the list on the left; the Mac and the explanation fixed on the right.
fn draw_split_layout(
    frame: &mut Frame,
    area: Rect,
    screen: &mut Screen,
    explained: (&str, &Explanation),
) {
    let [left_area, right_area] =
        Layout::horizontal([Constraint::Percentage(62), Constraint::Fill(1)]).areas(area);
    let [status_area, list_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(left_area);
    status_panel::draw_compact(frame, status_area, screen, false);
    let all_rows: Vec<usize> = (0..screen.rows.len()).collect();
    app_list::draw(frame, list_area, screen, &all_rows, "Apps");
    let [meters_area, explanation_area] =
        Layout::vertical([Constraint::Length(12), Constraint::Fill(1)]).areas(right_area);
    status_panel::draw_meters_panel(frame, meters_area, screen);
    explanation_panel::draw(frame, explanation_area, explained.0, explained.1);
}

/// Layout 3: the heaviest five as cards, the rest as a list.
fn draw_cards_layout(
    frame: &mut Frame,
    area: Rect,
    screen: &mut Screen,
    explained: (&str, &Explanation),
) {
    let [status_area, cards_area, list_area, explanation_area] = Layout::vertical([
        Constraint::Length(4),
        Constraint::Length(CARD_HEIGHT),
        Constraint::Fill(1),
        Constraint::Length(EXPLANATION_HEIGHT),
    ])
    .areas(area);
    status_panel::draw_compact(frame, status_area, screen, true);
    let selected_card = match screen.rows[screen.selected].target {
        RowTarget::App(app_index) if app_index < CARD_COUNT => Some(app_index),
        _ => None,
    };
    app_cards::draw(frame, cards_area, screen, selected_card);
    let rest: Vec<usize> = screen
        .rows
        .iter()
        .enumerate()
        .filter(
            |(_, row)| !matches!(row.target, RowTarget::App(app_index) if app_index < CARD_COUNT),
        )
        .map(|(row_index, _)| row_index)
        .collect();
    app_list::draw(frame, list_area, screen, &rest, "El resto");
    explanation_panel::draw(frame, explanation_area, explained.0, explained.1);
}

fn explain(snapshot: &Snapshot, row: &Row) -> (String, Explanation) {
    match row.target {
        RowTarget::App(app_index) => {
            let app = &snapshot.apps[app_index];
            (app.name.clone(), explain_app(app))
        }
        RowTarget::Process { app, process } => {
            let app = &snapshot.apps[app];
            let process = &app.processes[process];
            (process.name.clone(), explain_process(process, &app.kind))
        }
    }
}
