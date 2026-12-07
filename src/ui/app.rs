//! The window: its state and what each action does. It repaints while something moves and every
//! refresh otherwise, so it costs almost nothing at rest.

use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use eframe::egui::{Ui, ViewportBuilder};

use super::{
    footer::FooterState,
    icons::IconSet,
    keys::read_keys,
    rows::{Row, RowKey, build_rows},
    screen::Screen,
    screenshot::ScreenshotJob,
    snapshot_source::SnapshotSource,
    style,
    ui_action::UiAction,
    view,
};
use crate::{
    domain::{
        app_group::{SortKey, sort_apps},
        protection::{Guard, why_protected},
        snapshot::Snapshot,
    },
    system::live_feed::FRONT_INTERVAL,
};

const NOTICE_DURATION: Duration = Duration::from_secs(4);
const DEMO_LAST_ACTION: &str = "Claude cerró Slack hace 2 min";
const WINDOW_SIZE: [f32; 2] = [1100.0, 720.0];
const MIN_WINDOW_SIZE: [f32; 2] = [900.0, 600.0];

pub struct LaunchOptions {
    pub is_demo: bool,
    pub screenshot_path: Option<PathBuf>,
}

pub fn run(options: LaunchOptions) -> anyhow::Result<()> {
    let screenshot_path = options.screenshot_path.clone();
    let native_options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Monitoring")
            .with_inner_size(WINDOW_SIZE)
            .with_min_inner_size(MIN_WINDOW_SIZE),
        ..Default::default()
    };
    eframe::run_native(
        "Monitoring",
        native_options,
        Box::new(|creation| {
            style::install(&creation.egui_ctx);
            let (source, snapshot) = if options.is_demo {
                SnapshotSource::demo()
            } else {
                SnapshotSource::live(creation.egui_ctx.clone())?
            };
            Ok(Box::new(MonitoringApp::new(options, source, snapshot)))
        }),
    )
    .map_err(|error| anyhow::anyhow!("no se pudo abrir la ventana: {error}"))?;
    if let Some(path) = screenshot_path
        && !path.exists()
    {
        anyhow::bail!("no se pudo guardar la captura en {}", path.display());
    }
    Ok(())
}

struct MonitoringApp {
    snapshot: Snapshot,
    sort: SortKey,
    selected: Option<RowKey>,
    expanded: Option<String>,
    is_help_open: bool,
    source: SnapshotSource,
    should_scroll_to_selected: bool,
    icons: IconSet,
    notice: Option<(String, Instant)>,
    last_action: Option<String>,
    screenshot: Option<ScreenshotJob>,
}

impl MonitoringApp {
    fn new(options: LaunchOptions, source: SnapshotSource, mut snapshot: Snapshot) -> Self {
        let last_action = source.is_demo().then(|| DEMO_LAST_ACTION.to_string());
        sort_apps(&mut snapshot.apps, SortKey::Memory);
        Self {
            snapshot,
            sort: SortKey::Memory,
            selected: None,
            expanded: None,
            is_help_open: false,
            source,
            should_scroll_to_selected: false,
            icons: IconSet::default(),
            notice: None,
            last_action,
            screenshot: options.screenshot_path.map(ScreenshotJob::new),
        }
    }

    fn refresh(&mut self, is_in_front: bool) {
        if let Some(snapshot) = self.source.poll(is_in_front) {
            self.snapshot = snapshot;
            sort_apps(&mut self.snapshot.apps, self.sort);
        }
    }

    fn rows(&self) -> Vec<Row> {
        build_rows(&self.snapshot, self.expanded.as_deref())
    }

    fn selected_index(&self, rows: &[Row]) -> usize {
        self.selected
            .as_ref()
            .and_then(|key| rows.iter().position(|row| &row.key == key))
            .unwrap_or(0)
    }

    fn apply(&mut self, action: UiAction) {
        let rows = self.rows();
        let current = self.selected_index(&rows);
        match action {
            UiAction::MoveSelection(delta) => {
                let next = current
                    .saturating_add_signed(delta)
                    .min(rows.len().saturating_sub(1));
                self.selected = rows.get(next).map(|row| row.key.clone());
                self.should_scroll_to_selected = true;
            }
            UiAction::Select(key) => self.selected = Some(key),
            UiAction::ToggleExpanded => self.toggle_expanded(rows.get(current)),
            UiAction::Collapse => self.collapse(),
            UiAction::Sort(sort) => {
                self.sort = sort;
                sort_apps(&mut self.snapshot.apps, sort);
            }
            UiAction::ToggleHelp => self.is_help_open = !self.is_help_open,
            UiAction::CloseHelp => self.is_help_open = false,
            UiAction::CloseSelected { is_forced } => {
                self.close_selected(rows.get(current), is_forced)
            }
        }
    }

    /// Enter or a double click: opens the selected app, or closes it if it is already open.
    fn toggle_expanded(&mut self, row: Option<&Row>) {
        match row.map(|row| &row.key) {
            Some(RowKey::App(name)) if self.expanded.as_deref() == Some(name) => {
                self.expanded = None
            }
            Some(RowKey::App(name)) => {
                self.expanded = Some(name.clone());
                self.selected = Some(RowKey::App(name.clone()));
            }
            Some(RowKey::Process { .. }) => self.collapse(),
            None => {}
        }
    }

    fn collapse(&mut self) {
        if let Some(name) = self.expanded.take() {
            self.selected = Some(RowKey::App(name));
        }
    }

    /// What is protected is never closed (spec D). In the demo nothing is closed: it says what
    /// would happen.
    fn close_selected(&mut self, row: Option<&Row>, is_forced: bool) {
        let name = match row.map(|row| &row.key) {
            Some(RowKey::App(name) | RowKey::Process { app: name, .. }) => name.clone(),
            None => return,
        };
        let guard = Guard {
            monitoring_pid: std::process::id(),
            ..Guard::default()
        };
        let protected = self
            .snapshot
            .apps
            .iter()
            .find(|app| app.name == name)
            .and_then(|app| why_protected(app, &guard));
        let verb = if is_forced {
            "se forzaría el cierre de"
        } else {
            "se cerraría, como Cmd+Q,"
        };
        let notice = match protected {
            Some(reason) => format!("No se puede: {reason}"),
            None => format!("Demo: aquí {verb} {name}"),
        };
        self.notice = Some((notice, Instant::now()));
    }
}

impl eframe::App for MonitoringApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let is_in_front = ui.input(|input| input.viewport().focused.unwrap_or(true));
        self.refresh(is_in_front);
        if self
            .notice
            .as_ref()
            .is_some_and(|(_, shown_at)| shown_at.elapsed() >= NOTICE_DURATION)
        {
            self.notice = None;
        }
        let mut actions = read_keys(ui.ctx(), self.is_help_open);
        let rows = self.rows();
        let footer_state = FooterState {
            is_demo: self.source.is_demo(),
            notice: self.notice.as_ref().map(|(notice, _)| notice.as_str()),
            last_action: self.last_action.as_deref(),
        };
        let mut screen = Screen {
            snapshot: &self.snapshot,
            rows: &rows,
            selected: self.selected_index(&rows),
            sort: self.sort,
            icons: &mut self.icons,
            should_scroll_to_selected: self.should_scroll_to_selected,
            actions: Vec::new(),
        };
        view::draw(ui, &mut screen, &footer_state, self.is_help_open);
        actions.append(&mut screen.actions);
        self.should_scroll_to_selected = false;
        for action in actions {
            self.apply(action);
        }
        if let Some(screenshot) = &mut self.screenshot {
            screenshot.step(ui.ctx());
        }
        // The live window is woken by each reading; the demo and a notice need their own wake-up.
        if self.source.is_demo() {
            ui.ctx().request_repaint_after(FRONT_INTERVAL);
        }
        if self.notice.is_some() {
            ui.ctx().request_repaint_after(NOTICE_DURATION);
        }
    }
}
