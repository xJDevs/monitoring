//! The memory pressure macOS measures (spec A).

use super::sysctl::read_sysctl;
use crate::domain::status_light::MemoryPressure;

/// `None` if macOS does not answer, or answers something it does not document.
pub fn read_memory_pressure() -> Option<MemoryPressure> {
    let level: i32 = read_sysctl(c"kern.memorystatus_vm_pressure_level")?;
    MemoryPressure::from_sysctl_level(u32::try_from(level).ok()?)
}
