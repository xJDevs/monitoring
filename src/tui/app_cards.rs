//! Layout 3: the heaviest apps as big cards, with a big icon.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Modifier, Style},
    widgets::{Paragraph, Wrap},
};

use super::{
    meter::{Meter, MeterFill},
    panel::{focused_panel, panel},
    screen::Screen,
};
use crate::{
    domain::format::{format_bytes, format_percent},
    theme,
};

pub const CARD_COUNT: usize = 5;
/// Two borders, three rows of icon, two for the name and the bar.
pub const CARD_HEIGHT: u16 = 8;
const ICON_WIDTH: u16 = 6;
const ICON_HEIGHT: u16 = 3;

/// The first `CARD_COUNT` apps, side by side. `selected_app` is lit.
pub fn draw(frame: &mut Frame, area: Rect, screen: &mut Screen, selected_app: Option<usize>) {
    let count = screen.snapshot.apps.len().min(CARD_COUNT);
    let card_areas = Layout::horizontal(vec![Constraint::Fill(1); count]).split(area);
    let max_memory = screen
        .snapshot
        .apps
        .iter()
        .map(|app| app.memory_bytes())
        .max()
        .unwrap_or(1);
    for (app_index, &card_area) in card_areas.iter().enumerate() {
        draw_card(
            frame,
            card_area,
            screen,
            app_index,
            selected_app == Some(app_index),
            max_memory,
        );
    }
}

fn draw_card(
    frame: &mut Frame,
    area: Rect,
    screen: &mut Screen,
    app_index: usize,
    is_selected: bool,
    max_memory: u64,
) {
    let block = if is_selected {
        focused_panel("")
    } else {
        panel("")
    };
    let inner = block.inner(area).inner(Margin::new(1, 0));
    frame.render_widget(block, area);
    let app = &screen.snapshot.apps[app_index];
    let [top_area, name_area, bar_area] = Layout::vertical([
        Constraint::Length(ICON_HEIGHT),
        Constraint::Length(2),
        Constraint::Length(1),
    ])
    .areas(inner);
    let [icon_area, numbers_area] =
        Layout::horizontal([Constraint::Length(ICON_WIDTH), Constraint::Fill(1)])
            .spacing(1)
            .areas(top_area);
    screen.icons.draw(frame, icon_area, app);
    let numbers = vec![
        ratatui::text::Line::styled(
            format_bytes(app.memory_bytes()),
            Style::new().fg(theme::TEXT).add_modifier(Modifier::BOLD),
        ),
        ratatui::text::Line::styled(
            format!("{} CPU", format_percent(app.cpu_percent())),
            Style::new().fg(theme::CPU),
        ),
        ratatui::text::Line::styled(
            format!("{} proc.", app.process_count()),
            Style::new().fg(theme::TEXT_MUTED),
        ),
    ];
    frame.render_widget(Paragraph::new(numbers), numbers_area);
    let name_style = Style::new().fg(theme::TEXT).add_modifier(Modifier::BOLD);
    let name = Paragraph::new(app.name.as_str())
        .style(name_style)
        .wrap(Wrap { trim: true });
    frame.render_widget(name, name_area);
    let target = app.memory_bytes() as f64 / max_memory as f64;
    let shown = screen.bars.shown(&format!("card:{}", app.name), target);
    frame.render_widget(
        Meter {
            fraction: shown,
            fill: MeterFill::Weight,
        },
        bar_area,
    );
}
