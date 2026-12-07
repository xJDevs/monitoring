//! The memory pressure macOS measures, read with `sysctl` (spec A).

use std::process::Command;

use crate::domain::status_light::MemoryPressure;

const PRESSURE_KEY: &str = "kern.memorystatus_vm_pressure_level";

/// `None` if `sysctl` fails or answers something macOS does not document.
pub fn read_memory_pressure() -> Option<MemoryPressure> {
    let output = Command::new("/usr/sbin/sysctl")
        .args(["-n", PRESSURE_KEY])
        .output()
        .ok()?;
    let level = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .ok()?;
    MemoryPressure::from_sysctl_level(level)
}
