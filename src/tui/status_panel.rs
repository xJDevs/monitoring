//! The status light (spec A): the Mac's state in words, the app to blame, and RAM, swap and CPU.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use super::{
    meter::{Meter, MeterFill},
    panel::panel,
    screen::Screen,
};
use crate::{
    domain::format::{format_bytes, format_gigabytes_number, format_percent},
    theme,
};

/// The big version: the state on two lines and the three meters side by side.
pub fn draw_banner(frame: &mut Frame, area: Rect, screen: &mut Screen) {
    let block = panel("");
    let inner = block.inner(area).inner(ratatui::layout::Margin::new(1, 0));
    frame.render_widget(block, area);
    let [stripe_area, words_area] =
        Layout::horizontal([Constraint::Length(2), Constraint::Fill(1)]).areas(inner);
    let [label_area, culprit_area, _, meters_area] =
        Layout::vertical([1, 1, 1, 1].map(Constraint::Length)).areas(words_area);
    let status = &screen.snapshot.status;
    let color = theme::status_color(status.level);
    let stripe =
        Paragraph::new(vec![Line::from("▐"), Line::from("▐")]).style(Style::new().fg(color));
    frame.render_widget(stripe, stripe_area);
    let label = Span::styled(
        status.level.label(),
        Style::new().fg(color).add_modifier(Modifier::BOLD),
    );
    frame.render_widget(Paragraph::new(Line::from(label)), label_area);
    let culprit = status.culprit_phrase().unwrap_or_default();
    frame.render_widget(
        Paragraph::new(culprit).style(Style::new().fg(theme::TEXT)),
        culprit_area,
    );
    draw_meters_row(frame, meters_area, screen);
}

/// One line: «● Se está apretando · Google Chrome usa 3,2 GB», and the meters on a second line
/// if `with_meters`.
pub fn draw_compact(frame: &mut Frame, area: Rect, screen: &mut Screen, with_meters: bool) {
    let block = panel("");
    let inner = block.inner(area).inner(ratatui::layout::Margin::new(1, 0));
    frame.render_widget(block, area);
    let status = &screen.snapshot.status;
    let color = theme::status_color(status.level);
    let mut spans = vec![
        Span::styled("● ", Style::new().fg(color)),
        Span::styled(
            status.level.label(),
            Style::new().fg(color).add_modifier(Modifier::BOLD),
        ),
    ];
    if let Some(culprit) = status.culprit_phrase() {
        spans.push(Span::styled(" · ", Style::new().fg(theme::TEXT_MUTED)));
        spans.push(Span::styled(culprit, Style::new().fg(theme::TEXT)));
    }
    let [words_area, meters_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(inner);
    frame.render_widget(Paragraph::new(Line::from(spans)), words_area);
    if with_meters && meters_area.height > 0 {
        draw_meters_row(frame, meters_area, screen);
    }
}

/// The three meters stacked, each with its label and value above: the right column of layout 2.
pub fn draw_meters_panel(frame: &mut Frame, area: Rect, screen: &mut Screen) {
    let block = panel("Mac");
    let inner = block.inner(area).inner(ratatui::layout::Margin::new(1, 1));
    frame.render_widget(block, area);
    let [ram_area, swap_area, cpu_area] = Layout::vertical([Constraint::Length(2); 3])
        .spacing(1)
        .areas(inner);
    draw_memory_meters(frame, [ram_area, swap_area], screen);
    draw_cpu_meter(frame, cpu_area, screen);
}

/// RAM, swap and CPU side by side, in one row.
fn draw_meters_row(frame: &mut Frame, area: Rect, screen: &mut Screen) {
    let [ram_area, swap_area, cpu_area] = Layout::horizontal([
        Constraint::Fill(4),
        Constraint::Fill(3),
        Constraint::Fill(3),
    ])
    .spacing(3)
    .areas(area);
    draw_memory_meters(frame, [ram_area, swap_area], screen);
    draw_cpu_meter(frame, cpu_area, screen);
}

fn draw_memory_meters(frame: &mut Frame, [ram_area, swap_area]: [Rect; 2], screen: &mut Screen) {
    let memory = screen.snapshot.memory.clone();
    let ram_value = format!(
        "{} / {} GB",
        format_gigabytes_number(memory.used_bytes),
        format_gigabytes_number(memory.total_bytes)
    );
    let ram_fraction = fraction(memory.used_bytes, memory.total_bytes);
    let ram = screen.bars.shown("mac:ram", ram_fraction);
    draw_meter(
        frame,
        ram_area,
        "RAM",
        &ram_value,
        Meter {
            fraction: ram,
            fill: MeterFill::Weight,
        },
    );
    let swap_fraction = fraction(memory.swap_used_bytes, memory.swap_total_bytes);
    let swap = screen.bars.shown("mac:swap", swap_fraction);
    let swap_value = format_bytes(memory.swap_used_bytes);
    draw_meter(
        frame,
        swap_area,
        "Swap",
        &swap_value,
        Meter {
            fraction: swap,
            fill: MeterFill::Weight,
        },
    );
}

fn draw_cpu_meter(frame: &mut Frame, area: Rect, screen: &mut Screen) {
    let cpu_percent = screen.snapshot.cpu_percent;
    let cpu = screen.bars.shown("mac:cpu", f64::from(cpu_percent) / 100.0);
    let meter = Meter {
        fraction: cpu,
        fill: MeterFill::Solid(theme::CPU),
    };
    draw_meter(frame, area, "CPU", &format_percent(cpu_percent), meter);
}

/// In one row: «RAM ▇▇▇▇▇   26,4 / 32 GB». In two rows: the words above, the bar below.
fn draw_meter(frame: &mut Frame, area: Rect, label: &str, value: &str, meter: Meter) {
    let label_style = Style::new().fg(theme::TEXT_MUTED);
    let value_style = Style::new().fg(theme::TEXT);
    if area.height >= 2 {
        let [words_area, bar_area] = Layout::vertical([Constraint::Length(1); 2]).areas(area);
        let [label_area, value_area] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(value.chars().count() as u16),
        ])
        .areas(words_area);
        frame.render_widget(Paragraph::new(label).style(label_style), label_area);
        frame.render_widget(Paragraph::new(value).style(value_style), value_area);
        frame.render_widget(meter, bar_area);
        return;
    }
    let [label_area, bar_area, value_area] = Layout::horizontal([
        Constraint::Length(label.chars().count() as u16),
        Constraint::Fill(1),
        Constraint::Length(value.chars().count() as u16),
    ])
    .spacing(1)
    .areas(area);
    frame.render_widget(Paragraph::new(label).style(label_style), label_area);
    frame.render_widget(meter, bar_area);
    frame.render_widget(Paragraph::new(value).style(value_style), value_area);
}

fn fraction(part: u64, whole: u64) -> f64 {
    if whole == 0 {
        0.0
    } else {
        part as f64 / whole as f64
    }
}
