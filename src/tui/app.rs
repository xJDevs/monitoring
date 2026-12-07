//! The terminal app: its state and its loop. It redraws every frame while a bar moves and only
//! every refresh while nothing does, so it costs almost nothing at rest.

use std::time::{Duration, Instant};

use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;
use ratatui_image::picker::Picker;

use super::{
    bar_animation::BarAnimation,
    icons::IconSet,
    keys::{KeyOutcome, handle_key},
    layout_choice::LayoutChoice,
    rows::{Row, RowKey, build_rows},
    view,
};
use crate::domain::{
    app_group::{SortKey, sort_apps},
    demo_snapshot::demo_snapshot,
    snapshot::Snapshot,
};

const REFRESH_INTERVAL: Duration = Duration::from_secs(2);
const FRAME_INTERVAL: Duration = Duration::from_millis(33);
const DEMO_LAST_ACTION: &str = "Claude cerró Slack hace 2 min";

pub struct App {
    pub snapshot: Snapshot,
    pub sort: SortKey,
    pub layout: LayoutChoice,
    pub is_help_open: bool,
    pub bars: BarAnimation,
    pub icons: IconSet,
    pub last_action: Option<String>,
    selected: Option<RowKey>,
    expanded: Option<String>,
    refresh_count: u64,
}

impl App {
    fn new(icons: IconSet) -> Self {
        let mut snapshot = demo_snapshot(0);
        sort_apps(&mut snapshot.apps, SortKey::Memory);
        Self {
            snapshot,
            sort: SortKey::Memory,
            layout: LayoutChoice::Banner,
            is_help_open: false,
            bars: BarAnimation::default(),
            icons,
            last_action: Some(DEMO_LAST_ACTION.to_string()),
            selected: None,
            expanded: None,
            refresh_count: 0,
        }
    }

    fn refresh(&mut self) {
        self.refresh_count += 1;
        self.snapshot = demo_snapshot(self.refresh_count);
        sort_apps(&mut self.snapshot.apps, self.sort);
    }

    pub fn rows(&self) -> Vec<Row> {
        build_rows(&self.snapshot, self.expanded.as_deref())
    }

    pub fn selected_index(&self, rows: &[Row]) -> usize {
        self.selected
            .as_ref()
            .and_then(|key| rows.iter().position(|row| &row.key == key))
            .unwrap_or(0)
    }

    pub fn move_selection(&mut self, delta: isize) {
        let rows = self.rows();
        let last = rows.len().saturating_sub(1);
        let next = self
            .selected_index(&rows)
            .saturating_add_signed(delta)
            .min(last);
        self.selected = rows.get(next).map(|row| row.key.clone());
    }

    /// Enter: opens the selected app, or closes it if it is already open.
    pub fn toggle_expanded(&mut self) {
        let rows = self.rows();
        let Some(row) = rows.get(self.selected_index(&rows)) else {
            return;
        };
        match &row.key {
            RowKey::App(name) if self.expanded.as_deref() == Some(name) => self.expanded = None,
            RowKey::App(name) => {
                self.expanded = Some(name.clone());
                self.selected = Some(row.key.clone());
            }
            RowKey::Process { .. } => self.collapse(),
        }
    }

    pub fn collapse(&mut self) {
        if let Some(name) = self.expanded.take() {
            self.selected = Some(RowKey::App(name));
        }
    }

    pub fn set_sort(&mut self, sort: SortKey) {
        self.sort = sort;
        sort_apps(&mut self.snapshot.apps, sort);
    }
}

pub fn run(terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
    let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
    let mut app = App::new(IconSet::new(picker));
    let mut next_refresh = Instant::now() + REFRESH_INTERVAL;
    loop {
        terminal.draw(|frame| view::draw(frame, &mut app))?;
        app.bars.step();
        let until_refresh = next_refresh.saturating_duration_since(Instant::now());
        let timeout = if app.bars.is_moving() {
            FRAME_INTERVAL.min(until_refresh)
        } else {
            until_refresh
        };
        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
            && key.is_press()
            && handle_key(&mut app, key) == KeyOutcome::Quit
        {
            return Ok(());
        }
        if Instant::now() >= next_refresh {
            app.refresh();
            next_refresh = Instant::now() + REFRESH_INTERVAL;
        }
    }
}
