//! The per-process questions macOS answers (`libproc`), wrapped so the rest of the code never sees
//! `unsafe`. Who launched a process and its name are known for all of them; its numbers, path,
//! folder and arguments only for the processes of this user.

use std::{
    mem::{self, MaybeUninit},
    ptr,
};

use libc::{c_int, c_void, pid_t};

/// Room for processes that start between counting them and listing them.
const SPARE_PIDS: usize = 64;

/// What macOS tells about any process, even another user's.
pub struct ProcessIdentity {
    pub parent_pid: u32,
    /// Cut to 16 characters by macOS; the name of the executable is used when it can be read.
    pub short_name: String,
}

/// What macOS tells only about this user's processes.
pub struct ProcessUsage {
    /// The memory the Activity Monitor shows: what the process costs, in RAM, compressed or swapped.
    pub footprint_bytes: u64,
    /// Processor time used since it started, in `mach_absolute_time` units.
    pub cpu_time_ticks: u64,
    /// When it started, in `mach_absolute_time` units: tells it apart from a later one with its pid.
    pub started_at_ticks: u64,
}

pub fn all_pids() -> Vec<pid_t> {
    // SAFETY: with no buffer, `proc_listallpids` only says how many processes there are.
    let count = unsafe { libc::proc_listallpids(ptr::null_mut(), 0) };
    let Ok(count) = usize::try_from(count) else {
        return Vec::new();
    };
    let mut pids: Vec<pid_t> = vec![0; count + SPARE_PIDS];
    let buffer_size = c_int::try_from(pids.len() * mem::size_of::<pid_t>()).unwrap_or(c_int::MAX);
    // SAFETY: the buffer holds `buffer_size` bytes.
    let listed = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), buffer_size) };
    pids.truncate(usize::try_from(listed).unwrap_or(0));
    pids
}

pub fn identity(pid: pid_t) -> Option<ProcessIdentity> {
    let info: libc::proc_bsdshortinfo = pid_info(pid, libc::PROC_PIDT_SHORTBSDINFO)?;
    Some(ProcessIdentity {
        parent_pid: info.pbsi_ppid,
        short_name: c_chars_to_string(&info.pbsi_comm),
    })
}

pub fn usage(pid: pid_t) -> Option<ProcessUsage> {
    let mut info = MaybeUninit::<libc::rusage_info_v4>::uninit();
    // SAFETY: `info` has room for a `rusage_info_v4`, the flavor asked for.
    let status =
        unsafe { libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, info.as_mut_ptr().cast()) };
    if status != 0 {
        return None;
    }
    // SAFETY: macOS answered and filled it.
    let info = unsafe { info.assume_init() };
    Some(ProcessUsage {
        footprint_bytes: info.ri_phys_footprint,
        cpu_time_ticks: info.ri_user_time + info.ri_system_time,
        started_at_ticks: info.ri_proc_start_abstime,
    })
}

pub fn executable_path(pid: pid_t) -> Option<String> {
    let mut buffer = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    let buffer_size = u32::try_from(buffer.len()).ok()?;
    // SAFETY: the buffer holds `buffer_size` bytes.
    let length = unsafe { libc::proc_pidpath(pid, buffer.as_mut_ptr().cast(), buffer_size) };
    buffer.truncate(usize::try_from(length).ok().filter(|length| *length > 0)?);
    Some(String::from_utf8_lossy(&buffer).into_owned())
}

pub fn working_directory(pid: pid_t) -> Option<String> {
    let info: libc::proc_vnodepathinfo = pid_info(pid, libc::PROC_PIDVNODEPATHINFO)?;
    let path = c_chars_to_string(info.pvi_cdir.vip_path.as_flattened());
    (!path.is_empty()).then_some(path)
}

/// One `proc_pidinfo` answer of type `T`, whole or nothing.
fn pid_info<T: Copy>(pid: pid_t, flavor: c_int) -> Option<T> {
    let mut info = MaybeUninit::<T>::uninit();
    let size = c_int::try_from(mem::size_of::<T>()).ok()?;
    // SAFETY: `info` has room for `size` bytes, and macOS writes at most that.
    let written =
        unsafe { libc::proc_pidinfo(pid, flavor, 0, info.as_mut_ptr().cast::<c_void>(), size) };
    if written != size {
        return None;
    }
    // SAFETY: macOS filled all of it.
    Some(unsafe { info.assume_init() })
}

/// A fixed C text field, up to its first NUL.
fn c_chars_to_string(chars: &[libc::c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .map(|char| char.to_ne_bytes()[0])
        .take_while(|byte| *byte != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}
