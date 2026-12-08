//! Invented processes for the tests: no name, path or folder here comes from a real Mac.

use super::app_group::{AppGroup, ProcessSample};

pub const MIB: u64 = 1024 * 1024;
pub const CHROME_BINARY: &str = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
pub const CHROME_HELPER: &str = "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Framework.framework/Helpers/Google Chrome Helper (Renderer).app/Contents/MacOS/Google Chrome Helper (Renderer)";

pub fn process(pid: u32, parent_pid: u32, name: &str, path: &str) -> ProcessSample {
    ProcessSample {
        pid,
        parent_pid: Some(parent_pid),
        name: name.to_string(),
        path: path.to_string(),
        working_directory: None,
        is_automated_browser: false,
        is_measured: true,
        memory_bytes: 100 * MIB,
        cpu_percent: 1.0,
    }
}

pub fn in_folder(process: ProcessSample, folder: &str) -> ProcessSample {
    ProcessSample {
        working_directory: Some(folder.to_string()),
        ..process
    }
}

pub fn automated(process: ProcessSample) -> ProcessSample {
    ProcessSample {
        is_automated_browser: true,
        ..process
    }
}

/// Runs as another user: macOS does not let its numbers be read.
pub fn unmeasured(process: ProcessSample) -> ProcessSample {
    ProcessSample {
        is_measured: false,
        memory_bytes: 0,
        cpu_percent: 0.0,
        ..process
    }
}

pub fn using(process: ProcessSample, memory_mib: u64, cpu_percent: f32) -> ProcessSample {
    ProcessSample {
        memory_bytes: memory_mib * MIB,
        cpu_percent,
        ..process
    }
}

pub fn find<'a>(groups: &'a [AppGroup], name: &str) -> &'a AppGroup {
    groups
        .iter()
        .find(|group| group.name == name)
        .unwrap_or_else(|| panic!("no row named {name}: {:?}", names(groups)))
}

pub fn names(groups: &[AppGroup]) -> Vec<&str> {
    groups.iter().map(|group| group.name.as_str()).collect()
}
