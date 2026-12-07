//! The main list (spec B): icon, name, RAM, CPU, a RAM bar and how many processes, one row per
//! app. The open app shows its processes below it.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Modifier, Style},
    widgets::{Block, Paragraph},
};

use super::{
    meter::{Meter, MeterFill},
    panel::panel,
    rows::RowTarget,
    screen::Screen,
};
use crate::{
    domain::{
        app_group::SortKey,
        format::{format_bytes, format_percent},
    },
    theme,
};

/// Below this width the bar goes; below the next one, the process count. The name is never cut.
const MIN_WIDTH_FOR_BAR: u16 = 52;
const MIN_WIDTH_FOR_PROCESSES: u16 = 80;
const COLUMN_COUNT: usize = 9;

struct Columns {
    show_bar: bool,
    show_processes: bool,
    bar_width: u16,
}

impl Columns {
    fn for_width(width: u16) -> Self {
        Self {
            show_bar: width >= MIN_WIDTH_FOR_BAR,
            show_processes: width >= MIN_WIDTH_FOR_PROCESSES,
            bar_width: (width / 5).clamp(10, 26),
        }
    }

    /// Marker, icon, gap, name, RAM, CPU, gap, bar, processes.
    fn split(&self, area: Rect) -> [Rect; COLUMN_COUNT] {
        let bar = if self.show_bar { self.bar_width } else { 0 };
        let processes = if self.show_processes { 9 } else { 0 };
        Layout::horizontal([
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(9),
            Constraint::Length(7),
            Constraint::Length(if self.show_bar { 3 } else { 0 }),
            Constraint::Length(bar),
            Constraint::Length(processes),
        ])
        .areas(area)
    }
}

/// Draws the rows whose indices are in `shown_rows`, keeping the selected one in view.
pub fn draw(frame: &mut Frame, area: Rect, screen: &mut Screen, shown_rows: &[usize], title: &str) {
    let block = panel(title);
    let inner = block.inner(area).inner(Margin::new(1, 0));
    frame.render_widget(block, area);
    let columns = Columns::for_width(inner.width);
    let [header_area, rows_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(inner);
    draw_header(frame, header_area, &columns, screen.sort);
    let visible = usize::from(rows_area.height);
    let selected_position = shown_rows
        .iter()
        .position(|&row| row == screen.selected)
        .unwrap_or(0);
    let first = (selected_position + 1).saturating_sub(visible);
    let max_memory = screen
        .snapshot
        .apps
        .iter()
        .map(|app| app.memory_bytes())
        .max()
        .unwrap_or(1);
    for (offset, &row_index) in shown_rows.iter().skip(first).take(visible).enumerate() {
        let row_area = Rect {
            y: rows_area.y + offset as u16,
            height: 1,
            ..rows_area
        };
        draw_row(frame, row_area, screen, row_index, &columns, max_memory);
    }
}

fn draw_header(frame: &mut Frame, area: Rect, columns: &Columns, sort: SortKey) {
    let cells = columns.split(area);
    let muted = Style::new().fg(theme::TEXT_MUTED);
    let active = Style::new().fg(theme::ACCENT).add_modifier(Modifier::BOLD);
    let (ram_style, cpu_style) = match sort {
        SortKey::Memory => (active, muted),
        SortKey::Cpu => (muted, active),
    };
    let ram = if sort == SortKey::Memory {
        "▼ RAM"
    } else {
        "RAM"
    };
    let cpu = if sort == SortKey::Cpu {
        "▼ CPU"
    } else {
        "CPU"
    };
    frame.render_widget(Paragraph::new("App").style(muted), cells[3]);
    frame.render_widget(right(ram).style(ram_style), cells[4]);
    frame.render_widget(right(cpu).style(cpu_style), cells[5]);
    frame.render_widget(right("Procesos").style(muted), cells[8]);
}

fn draw_row(
    frame: &mut Frame,
    area: Rect,
    screen: &mut Screen,
    row_index: usize,
    columns: &Columns,
    max_memory: u64,
) {
    let is_selected = row_index == screen.selected;
    let cells = columns.split(area);
    if is_selected {
        frame.render_widget(
            Block::new().style(Style::new().bg(theme::SURFACE_RAISED)),
            area,
        );
        frame.render_widget(
            Paragraph::new("▌").style(Style::new().fg(theme::ACCENT)),
            cells[0],
        );
    }
    let snapshot = screen.snapshot;
    let name_style = if is_selected {
        Style::new().fg(theme::TEXT).add_modifier(Modifier::BOLD)
    } else {
        Style::new().fg(theme::TEXT)
    };
    let (memory_bytes, cpu_percent, bar_key) = match screen.rows[row_index].target {
        RowTarget::App(app_index) => {
            let app = &snapshot.apps[app_index];
            screen.icons.draw(frame, cells[1], app);
            frame.render_widget(
                Paragraph::new(app.name.as_str()).style(name_style),
                cells[3],
            );
            let count = app.process_count().to_string();
            frame.render_widget(
                right(&count).style(Style::new().fg(theme::TEXT_MUTED)),
                cells[8],
            );
            (
                app.memory_bytes(),
                app.cpu_percent(),
                format!("app:{}", app.name),
            )
        }
        RowTarget::Process { app, process } => {
            let process = &snapshot.apps[app].processes[process];
            frame.render_widget(
                Paragraph::new(" └").style(Style::new().fg(theme::LINE_STRONG)),
                cells[1],
            );
            let name_style = name_style.fg(theme::TEXT_MUTED);
            frame.render_widget(
                Paragraph::new(process.name.as_str()).style(name_style),
                cells[3],
            );
            (
                process.memory_bytes,
                process.cpu_percent,
                format!("process:{}", process.pid),
            )
        }
    };
    frame.render_widget(
        right(&format_bytes(memory_bytes)).style(Style::new().fg(theme::TEXT)),
        cells[4],
    );
    frame.render_widget(
        right(&format_percent(cpu_percent)).style(Style::new().fg(theme::CPU)),
        cells[5],
    );
    if columns.show_bar {
        let shown = screen
            .bars
            .shown(&bar_key, memory_bytes as f64 / max_memory as f64);
        frame.render_widget(
            Meter {
                fraction: shown,
                fill: MeterFill::Weight,
            },
            cells[7],
        );
    }
}

fn right(text: &str) -> Paragraph<'_> {
    Paragraph::new(text).alignment(Alignment::Right)
}
