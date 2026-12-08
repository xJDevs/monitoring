//! One row of the list: an app, a project's agent sessions, what was left without an owner, macOS,
//! or a loose program; with its processes added up.

use super::agent::Agent;

/// What macOS says about one process at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessSample {
    pub pid: u32,
    /// Who launched it; `None` when macOS does not say.
    pub parent_pid: Option<u32>,
    pub name: String,
    /// The executable; empty when macOS does not let it be read.
    pub path: String,
    /// The folder it started in, when it can be read.
    pub working_directory: Option<String>,
    /// A browser driven by a program (`--remote-debugging-port`, `--headless`…), not by you.
    pub is_automated_browser: bool,
    /// `false` when macOS does not let its memory and processor be read: what runs as another user
    /// (macOS itself, and apps that run as administrator). Then both numbers are 0.
    pub is_measured: bool,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
}

/// What a row is, which decides its icon, its explanation and what to do about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppKind {
    /// An app you opened, with the `.app` its icon comes from.
    Bundle {
        bundle_path: String,
    },
    /// The sessions of an agent opened in one project folder, with everything they launched.
    Project {
        agent: Agent,
        project: String,
        session_count: usize,
    },
    /// Left running after whoever launched it ended; `origin` says where it came from.
    Ownerless {
        origin: String,
    },
    System,
    /// A program outside any app, grouped by its name.
    Loose,
}

pub const SYSTEM_GROUP_NAME: &str = "Sistema";

#[derive(Debug, Clone, PartialEq)]
pub struct AppGroup {
    pub name: String,
    pub kind: AppKind,
    pub processes: Vec<ProcessSample>,
}

impl AppGroup {
    pub fn memory_bytes(&self) -> u64 {
        self.processes
            .iter()
            .map(|process| process.memory_bytes)
            .sum()
    }

    pub fn cpu_percent(&self) -> f32 {
        self.processes
            .iter()
            .map(|process| process.cpu_percent)
            .sum()
    }

    pub fn process_count(&self) -> usize {
        self.processes.len()
    }

    /// How many of its processes macOS does not let be measured.
    pub fn unmeasured_count(&self) -> usize {
        self.processes
            .iter()
            .filter(|process| !process.is_measured)
            .count()
    }

    /// `false` when none of its processes could be measured: its numbers would be a made-up 0.
    pub fn is_measured(&self) -> bool {
        self.processes.iter().any(|process| process.is_measured)
    }
}

/// What the list is ordered by: `m` for memory, `p` for CPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    Memory,
    Cpu,
}

/// Heaviest first, and each app's processes heaviest first too.
pub fn sort_apps(apps: &mut [AppGroup], key: SortKey) {
    for app in apps.iter_mut() {
        app.processes.sort_by(|left, right| match key {
            SortKey::Memory => right.memory_bytes.cmp(&left.memory_bytes),
            SortKey::Cpu => right.cpu_percent.total_cmp(&left.cpu_percent),
        });
    }
    apps.sort_by(|left, right| match key {
        SortKey::Memory => right.memory_bytes().cmp(&left.memory_bytes()),
        SortKey::Cpu => right.cpu_percent().total_cmp(&left.cpu_percent()),
    });
}
