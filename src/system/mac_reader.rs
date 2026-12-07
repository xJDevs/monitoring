//! Reads the Mac with `sysinfo`: every process with who launched it, where it lives, the folder it
//! started in and its numbers; plus memory, swap and the whole processor.

use std::{collections::HashSet, time::Instant};

use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use super::memory_pressure::read_memory_pressure;
use crate::domain::{
    app_group::ProcessSample,
    cpu_watch::CpuWatch,
    snapshot::{MacReading, MemoryUsage},
    status_light::MemoryPressure,
};

/// The flags a browser gets when a program (Puppeteer, Playwright) drives it.
const AUTOMATION_FLAGS: [&str; 3] = [
    "--remote-debugging-port",
    "--remote-debugging-pipe",
    "--headless",
];

/// A process, told apart from a later one that gets the same pid.
type ProcessIdentity = (Pid, u64);

pub struct MacReader {
    system: System,
    cpu_watch: CpuWatch,
    started: Instant,
    /// The processes whose path, folder and arguments were already read.
    known: HashSet<ProcessIdentity>,
}

impl MacReader {
    pub fn new() -> anyhow::Result<Self> {
        let system =
            System::new().map_err(|error| anyhow::anyhow!("no se pudo leer la Mac: {error:?}"))?;
        Ok(Self {
            system,
            cpu_watch: CpuWatch::default(),
            started: Instant::now(),
            known: HashSet::new(),
        })
    }

    /// One reading. The processor numbers need two readings: the first one says 0 %.
    pub fn read(&mut self) -> MacReading {
        let numbers = ProcessRefreshKind::nothing().with_memory().with_cpu();
        self.system
            .refresh_processes_specifics(ProcessesToUpdate::All, true, numbers);
        self.read_details_of_new_processes();
        self.system.refresh_memory();
        self.system.refresh_cpu_usage();
        let cpu_percent = self.system.global_cpu_usage();
        let core_count = self.system.cpus().len().max(1) as f32;
        let now_ms = self.started.elapsed().as_millis() as u64;
        let processes = self
            .system
            .processes()
            .values()
            .map(|process| to_sample(process, core_count))
            .collect();
        MacReading {
            processes,
            memory: MemoryUsage {
                used_bytes: self.system.used_memory(),
                total_bytes: self.system.total_memory(),
                swap_used_bytes: self.system.used_swap(),
                swap_total_bytes: self.system.total_swap(),
            },
            cpu_percent,
            pressure: read_memory_pressure().unwrap_or(MemoryPressure::Normal),
            is_cpu_sustained_high: self.cpu_watch.is_sustained_high(cpu_percent, now_ms),
        }
    }
}

/// The processor as a share of the whole Mac, like the total: `sysinfo` counts one core as 100 %.
impl MacReader {
    /// Path, folder and arguments, once per process: they do not change, and asking again for the
    /// ones macOS does not let us read (other users' processes) costs most of the reading.
    fn read_details_of_new_processes(&mut self) {
        let current: HashSet<ProcessIdentity> = self
            .system
            .processes()
            .values()
            .map(|process| (process.pid(), process.start_time()))
            .collect();
        let new_pids: Vec<Pid> = current
            .difference(&self.known)
            .map(|(pid, _)| *pid)
            .collect();
        if !new_pids.is_empty() {
            let details = ProcessRefreshKind::nothing()
                .with_exe(UpdateKind::Always)
                .with_cwd(UpdateKind::Always)
                .with_cmd(UpdateKind::Always);
            self.system.refresh_processes_specifics(
                ProcessesToUpdate::Some(&new_pids),
                false,
                details,
            );
        }
        self.known = current;
    }
}

fn to_sample(process: &Process, core_count: f32) -> ProcessSample {
    let is_automated_browser = process.cmd().iter().any(|argument| {
        let argument = argument.to_string_lossy();
        AUTOMATION_FLAGS
            .iter()
            .any(|flag| argument.starts_with(flag))
    });
    ProcessSample {
        pid: process.pid().as_u32(),
        parent_pid: process.parent().map(Pid::as_u32),
        name: process.name().to_string_lossy().into_owned(),
        path: process
            .exe()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default(),
        working_directory: process
            .cwd()
            .map(|folder| folder.to_string_lossy().into_owned()),
        is_automated_browser,
        memory_bytes: process.memory(),
        cpu_percent: process.cpu_usage() / core_count,
    }
}
