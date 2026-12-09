//! The window: its state and what each action does. It repaints while something moves and every
//! refresh otherwise, so it costs almost nothing at rest.

use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use eframe::egui::{Context, Ui, ViewportBuilder};

use super::{
    app_icon::app_icon,
    closing::{CloseRequest, CloseStep, Closer, ForceQuestion},
    footer::FooterState,
    icons::IconSet,
    keys::read_keys,
    rows::{Row, RowKey, build_rows},
    screen::Screen,
    screenshot::ScreenshotJob,
    snapshot_source::SnapshotSource,
    style,
    ui_action::UiAction,
    view::{self, Overlay},
};
use crate::{
    config::action_log,
    domain::{
        app_group::{SortKey, sort_apps},
        snapshot::Snapshot,
    },
    system::{clock::now_unix_seconds, live_feed::FRONT_INTERVAL},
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
    let mut viewport = ViewportBuilder::default()
        .with_title("Monitoring")
        .with_inner_size(WINDOW_SIZE)
        .with_min_inner_size(MIN_WINDOW_SIZE);
    if let Some(icon) = app_icon() {
        viewport = viewport.with_icon(icon);
    }
    let native_options = eframe::NativeOptions {
        viewport,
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
    force_question: Option<ForceQuestion>,
    closer: Closer,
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
            force_question: None,
            closer: Closer::new(),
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
            if !self.source.is_demo() {
                self.last_action =
                    action_log::last_action().map(|action| action.describe(now_unix_seconds()));
            }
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

    fn apply(&mut self, window: &Context, action: UiAction) {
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
                if let Some(row) = rows.get(current) {
                    self.close(window, row, is_forced, false);
                }
            }
            UiAction::ConfirmForce => self.confirm_force(window, &rows),
            UiAction::CancelForce => self.force_question = None,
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

    fn close(&mut self, window: &Context, row: &Row, is_forced: bool, is_confirmed: bool) {
        let request = CloseRequest {
            is_forced,
            is_confirmed,
            is_demo: self.source.is_demo(),
        };
        match self.closer.request(window, &self.snapshot, row, request) {
            CloseStep::Notice(notice) => self.show_notice(notice),
            CloseStep::AskToForce(question) => self.force_question = Some(question),
        }
    }

    /// The yes to forcing: the row is looked up again, because the list may have moved meanwhile.
    fn confirm_force(&mut self, window: &Context, rows: &[Row]) {
        let Some(question) = self.force_question.take() else {
            return;
        };
        match rows.iter().find(|row| row.key == question.key) {
            Some(row) => self.close(window, row, true, true),
            None => self.show_notice(format!("{} ya no está abierto.", question.name)),
        }
    }

    fn show_notice(&mut self, notice: String) {
        self.notice = Some((notice, Instant::now()));
    }
}

/// The force question goes over the help, and either one takes the keys.
fn overlay(force_question: Option<&ForceQuestion>, is_help_open: bool) -> Overlay<'_> {
    match force_question {
        Some(question) => Overlay::ForceQuestion(question),
        None if is_help_open => Overlay::Help,
        None => Overlay::None,
    }
}

impl eframe::App for MonitoringApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let is_in_front = ui.input(|input| input.viewport().focused.unwrap_or(true));
        self.refresh(is_in_front);
        if let Some(outcome) = self.closer.finished() {
            self.show_notice(outcome);
        }
        if self
            .notice
            .as_ref()
            .is_some_and(|(_, shown_at)| shown_at.elapsed() >= NOTICE_DURATION)
        {
            self.notice = None;
        }
        let overlay = overlay(self.force_question.as_ref(), self.is_help_open);
        let mut actions = read_keys(ui.ctx(), overlay);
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
        view::draw(ui, &mut screen, &footer_state, overlay);
        actions.append(&mut screen.actions);
        self.should_scroll_to_selected = false;
        let window = ui.ctx().clone();
        // An action changes what is shown; it shows now, not at the next reading.
        if !actions.is_empty() {
            window.request_repaint();
        }
        for action in actions {
            self.apply(&window, action);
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
