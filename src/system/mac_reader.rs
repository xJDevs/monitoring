//! Reads the Mac straight from macOS: every process with who launched it, where it lives, the folder
//! it started in and its numbers (the memory the Activity Monitor shows); plus memory in use, swap
//! and the whole processor. Path, folder and arguments are read once per process.

use std::{collections::HashMap, time::Instant};

use libc::pid_t;

use super::{
    host_stats::{CpuTicks, Host},
    libproc::{self, ProcessIdentity, ProcessUsage},
    memory_pressure::read_memory_pressure,
    process_arguments::{arguments_buffer, process_arguments},
};
use crate::domain::{
    app_group::ProcessSample, cpu_watch::CpuWatch, snapshot::MacReading,
    status_light::MemoryPressure,
};

/// The flags a browser gets when a program (Puppeteer, Playwright) drives it.
const AUTOMATION_FLAGS: [&str; 3] = [
    "--remote-debugging-port",
    "--remote-debugging-pipe",
    "--headless",
];

/// A process, told apart from a later one that gets the same pid. Another user's process does not
/// say when it started: its parent stands in.
type ProcessKey = (pid_t, u64);

/// What does not change while a process lives.
#[derive(Debug, Clone)]
struct ProcessDetails {
    path: Option<String>,
    working_directory: Option<String>,
    is_automated_browser: bool,
}

pub struct MacReader {
    host: Host,
    cpu_watch: CpuWatch,
    started: Instant,
    details: HashMap<ProcessKey, ProcessDetails>,
    /// Each process's processor time at the last reading, to know how much it used since.
    previous_cpu_ticks: HashMap<ProcessKey, u64>,
    previous_host_ticks: CpuTicks,
    previous_read_at: Instant,
    arguments_buffer: Vec<u8>,
}

impl MacReader {
    pub fn new() -> Self {
        let host = Host::new();
        let previous_host_ticks = host.cpu_ticks();
        Self {
            host,
            cpu_watch: CpuWatch::default(),
            started: Instant::now(),
            details: HashMap::new(),
            previous_cpu_ticks: HashMap::new(),
            previous_host_ticks,
            previous_read_at: Instant::now(),
            arguments_buffer: arguments_buffer(),
        }
    }

    /// One reading. The processor numbers are since the last one, so the first one says 0 %.
    pub fn read(&mut self) -> MacReading {
        let elapsed_ns = self.previous_read_at.elapsed().as_nanos() as f64;
        self.previous_read_at = Instant::now();
        let mut details = HashMap::new();
        let mut cpu_ticks = HashMap::new();
        let mut processes = Vec::new();
        for pid in libproc::all_pids() {
            let Some(identity) = libproc::identity(pid) else {
                continue;
            };
            let usage = libproc::usage(pid);
            let key = (
                pid,
                usage
                    .as_ref()
                    .map_or(u64::from(identity.parent_pid), |usage| {
                        usage.started_at_ticks
                    }),
            );
            let process_details = self
                .details
                .remove(&key)
                .unwrap_or_else(|| read_details(pid, usage.is_some(), &mut self.arguments_buffer));
            let cpu_percent = usage.as_ref().map_or(0.0, |usage| {
                let previous = self.previous_cpu_ticks.get(&key).copied();
                cpu_ticks.insert(key, usage.cpu_time_ticks);
                self.cpu_share_percent(usage, previous, elapsed_ns)
            });
            processes.push(to_sample(
                pid,
                &identity,
                usage.as_ref(),
                &process_details,
                cpu_percent,
            ));
            details.insert(key, process_details);
        }
        self.details = details;
        self.previous_cpu_ticks = cpu_ticks;
        self.whole_mac_reading(processes)
    }

    fn whole_mac_reading(&mut self, processes: Vec<ProcessSample>) -> MacReading {
        let host_ticks = self.host.cpu_ticks();
        let cpu_percent = host_ticks.busy_percent_since(&self.previous_host_ticks);
        self.previous_host_ticks = host_ticks;
        let now_ms = self.started.elapsed().as_millis() as u64;
        MacReading {
            processes,
            memory: self.host.memory_usage(),
            cpu_percent,
            pressure: read_memory_pressure().unwrap_or(MemoryPressure::Normal),
            is_cpu_sustained_high: self.cpu_watch.is_sustained_high(cpu_percent, now_ms),
        }
    }

    /// Its part of the whole Mac since the last reading, like the total: 100 % is every core busy.
    fn cpu_share_percent(
        &self,
        usage: &ProcessUsage,
        previous: Option<u64>,
        elapsed_ns: f64,
    ) -> f32 {
        let Some(previous) = previous else {
            return 0.0;
        };
        let (numer, denom) = self.host.timebase;
        let used_ns = usage.cpu_time_ticks.saturating_sub(previous) as f64 * f64::from(numer)
            / f64::from(denom);
        cpu_share(used_ns, elapsed_ns, self.host.core_count)
    }
}

/// Processor time used over the time that passed, as a share of all the cores.
fn cpu_share(used_ns: f64, elapsed_ns: f64, core_count: u32) -> f32 {
    if elapsed_ns <= 0.0 {
        return 0.0;
    }
    (used_ns / (elapsed_ns * f64::from(core_count)) * 100.0).clamp(0.0, 100.0) as f32
}

/// Folder and arguments can only be read for this user's processes; the path, for almost all.
fn read_details(pid: pid_t, is_own: bool, arguments_buffer: &mut [u8]) -> ProcessDetails {
    let is_automated_browser = is_own
        && process_arguments(pid, arguments_buffer)
            .iter()
            .any(|argument| {
                AUTOMATION_FLAGS
                    .iter()
                    .any(|flag| argument.starts_with(flag))
            });
    ProcessDetails {
        path: libproc::executable_path(pid),
        working_directory: is_own.then(|| libproc::working_directory(pid)).flatten(),
        is_automated_browser,
    }
}

fn to_sample(
    pid: pid_t,
    identity: &ProcessIdentity,
    usage: Option<&ProcessUsage>,
    details: &ProcessDetails,
    cpu_percent: f32,
) -> ProcessSample {
    let path = details.path.clone().unwrap_or_default();
    let name = path
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .map_or_else(|| identity.short_name.clone(), str::to_string);
    ProcessSample {
        pid: u32::try_from(pid).unwrap_or(0),
        parent_pid: Some(identity.parent_pid),
        name,
        path,
        working_directory: details.working_directory.clone(),
        is_automated_browser: details.is_automated_browser,
        is_measured: usage.is_some(),
        memory_bytes: usage.map_or(0, |usage| usage.footprint_bytes),
        cpu_percent,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processor_is_a_share_of_the_whole_mac() {
        let second_ns = 1_000_000_000.0;
        assert_eq!(cpu_share(second_ns, second_ns, 10), 10.0);
        assert_eq!(cpu_share(10.0 * second_ns, second_ns, 10), 100.0);
        assert_eq!(cpu_share(second_ns, 0.0, 10), 0.0);
    }
}
