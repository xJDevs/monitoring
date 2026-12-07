//! One row per app: its processes added up.

/// What macOS says about one process at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessSample {
    pub pid: u32,
    pub name: String,
    pub path: String,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
}

/// Where a group comes from: a `.app`, macOS itself, or what runs outside an app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppKind {
    Bundle { bundle_path: String },
    System,
    Developer,
}

pub const SYSTEM_GROUP_NAME: &str = "Sistema";
pub const DEVELOPER_GROUP_NAME: &str = "Terminal y desarrollo";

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
