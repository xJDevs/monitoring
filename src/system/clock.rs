//! The local time, for the action log: «2026-12-07 14:03:12».

use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

pub fn local_time_text(unix_seconds: u64) -> String {
    let time = libc::time_t::try_from(unix_seconds).unwrap_or_default();
    // SAFETY: `tm` is plain data; `localtime_r` fills it and keeps no pointer to it.
    let mut parts: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers point to live values for the whole call.
    if unsafe { libc::localtime_r(&time, &mut parts) }.is_null() {
        return unix_seconds.to_string();
    }
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        parts.tm_year + 1900,
        parts.tm_mon + 1,
        parts.tm_mday,
        parts.tm_hour,
        parts.tm_min,
        parts.tm_sec
    )
}
