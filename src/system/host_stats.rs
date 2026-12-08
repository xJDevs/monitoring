//! The numbers of the whole Mac: memory in use, swap, how many cores and how busy they are.

use std::mem::MaybeUninit;

use libc::{c_int, integer_t, mach_msg_type_number_t, mach_port_t};

use super::sysctl::read_sysctl;
use crate::domain::snapshot::MemoryUsage;

/// The four processor counters macOS keeps: user, system, idle and nice.
#[derive(Debug, Clone, Copy, Default)]
pub struct CpuTicks {
    busy: u64,
    total: u64,
}

impl CpuTicks {
    /// How busy the whole Mac was between `earlier` and `self`, from 0 to 100.
    pub fn busy_percent_since(&self, earlier: &Self) -> f32 {
        let total = self.total.saturating_sub(earlier.total);
        if total == 0 {
            return 0.0;
        }
        let busy = self.busy.saturating_sub(earlier.busy);
        (busy as f64 / total as f64 * 100.0) as f32
    }
}

pub struct Host {
    port: mach_port_t,
    page_bytes: u64,
    pub core_count: u32,
    /// `mach_absolute_time` units to nanoseconds: multiply, then divide.
    pub timebase: (u32, u32),
}

impl Host {
    pub fn new() -> Self {
        // SAFETY: `sysconf` only reads a value.
        let page_bytes = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        Self {
            port: host_port(),
            page_bytes: u64::try_from(page_bytes).unwrap_or(4096),
            core_count: read_sysctl::<c_int>(c"hw.logicalcpu")
                .and_then(|count| u32::try_from(count).ok())
                .unwrap_or(1)
                .max(1),
            timebase: timebase(),
        }
    }

    /// «Memoria usada» the way the Activity Monitor counts it: apps, wired and compressed.
    pub fn memory_usage(&self) -> MemoryUsage {
        let swap: Option<libc::xsw_usage> = read_sysctl(c"vm.swapusage");
        let used_bytes = self
            .statistics::<libc::vm_statistics64>(libc::HOST_VM_INFO64)
            .map_or(0, |stats| {
                let app_pages = u64::from(stats.internal_page_count)
                    .saturating_sub(u64::from(stats.purgeable_count));
                let pages = app_pages
                    + u64::from(stats.wire_count)
                    + u64::from(stats.compressor_page_count);
                pages * self.page_bytes
            });
        MemoryUsage {
            used_bytes,
            total_bytes: read_sysctl::<u64>(c"hw.memsize").unwrap_or(0),
            swap_used_bytes: swap.map_or(0, |swap| swap.xsu_used),
            swap_total_bytes: swap.map_or(0, |swap| swap.xsu_total),
        }
    }

    pub fn cpu_ticks(&self) -> CpuTicks {
        self.statistics::<libc::host_cpu_load_info>(libc::HOST_CPU_LOAD_INFO)
            .map_or_else(CpuTicks::default, |load| {
                let ticks = load.cpu_ticks.map(u64::from);
                let idle = ticks[libc::CPU_STATE_IDLE as usize];
                let total: u64 = ticks.iter().sum();
                CpuTicks {
                    busy: total - idle,
                    total,
                }
            })
    }

    /// One `host_statistics64` answer of type `T`, counted in `integer_t` as macOS expects.
    fn statistics<T: Copy>(&self, flavor: c_int) -> Option<T> {
        let mut info = MaybeUninit::<T>::uninit();
        let mut count = mach_msg_type_number_t::try_from(
            std::mem::size_of::<T>() / std::mem::size_of::<integer_t>(),
        )
        .ok()?;
        // SAFETY: `info` has room for `count` integers, and macOS writes at most that many.
        let status = unsafe {
            libc::host_statistics64(self.port, flavor, info.as_mut_ptr().cast(), &mut count)
        };
        if status != libc::KERN_SUCCESS {
            return None;
        }
        // SAFETY: macOS answered and filled it.
        Some(unsafe { info.assume_init() })
    }
}

#[expect(
    deprecated,
    reason = "libc points to the mach2 crate for it; it is the same macOS function and not worth another dependency"
)]
fn host_port() -> mach_port_t {
    // SAFETY: it only returns the port of this Mac, which this process keeps for its lifetime.
    unsafe { libc::mach_host_self() }
}

#[expect(
    deprecated,
    reason = "libc points to the mach2 crate for it; it is the same macOS function and not worth another dependency"
)]
fn timebase() -> (u32, u32) {
    let mut timebase = libc::mach_timebase_info { numer: 1, denom: 1 };
    // SAFETY: `timebase` is a valid struct to fill.
    unsafe { libc::mach_timebase_info(&mut timebase) };
    (timebase.numer, timebase.denom.max(1))
}
