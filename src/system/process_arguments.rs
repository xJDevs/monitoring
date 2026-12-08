//! The arguments a process was started with (`KERN_PROCARGS2`): only needed to tell a browser
//! driven by a program (Puppeteer, Playwright) from yours.

use std::{mem, ptr};

use libc::{c_int, c_void, pid_t};

use super::sysctl::read_sysctl;

/// Used when macOS does not say how long arguments can be.
const FALLBACK_ARGUMENTS_BYTES: usize = 256 * 1024;

/// Room for the longest arguments macOS allows; made once and reused for every process.
pub fn arguments_buffer() -> Vec<u8> {
    let max_bytes = read_sysctl::<c_int>(c"kern.argmax")
        .and_then(|bytes| usize::try_from(bytes).ok())
        .unwrap_or(FALLBACK_ARGUMENTS_BYTES);
    vec![0; max_bytes]
}

/// The arguments, without the program itself. Empty if macOS does not let them be read.
pub fn process_arguments(pid: pid_t, buffer: &mut [u8]) -> Vec<String> {
    let mut size = buffer.len();
    let mut name = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    // SAFETY: `buffer` holds `size` bytes, and `sysctl` writes at most `size`.
    let status = unsafe {
        libc::sysctl(
            name.as_mut_ptr(),
            3,
            buffer.as_mut_ptr().cast::<c_void>(),
            &mut size,
            ptr::null_mut(),
            0,
        )
    };
    if status != 0 {
        return Vec::new();
    }
    parse_arguments(&buffer[..size.min(buffer.len())])
}

/// The layout: how many arguments (a C `int`), the executable's path, padding NULs, then the
/// arguments one after the other, each ending in NUL. The environment follows; it is never read.
fn parse_arguments(buffer: &[u8]) -> Vec<String> {
    let count_size = mem::size_of::<c_int>();
    let Some(count_bytes) = buffer.get(..count_size) else {
        return Vec::new();
    };
    let count = c_int::from_ne_bytes(count_bytes.try_into().unwrap_or_default());
    let rest = &buffer[count_size..];
    let after_path = rest
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(rest.len());
    let rest = &rest[after_path..];
    let first_argument = rest
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(rest.len());
    rest[first_argument..]
        .split(|byte| *byte == 0)
        .take(usize::try_from(count).unwrap_or(0))
        .skip(1)
        .map(|argument| String::from_utf8_lossy(argument).into_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buffer(count: c_int, parts: &[&str]) -> Vec<u8> {
        let mut buffer = count.to_ne_bytes().to_vec();
        buffer.extend_from_slice(b"/opt/faro/navegador\0\0\0\0");
        for part in parts {
            buffer.extend_from_slice(part.as_bytes());
            buffer.push(0);
        }
        buffer
    }

    #[test]
    fn reads_the_arguments_and_never_the_environment() {
        let bytes = buffer(
            3,
            &[
                "navegador",
                "--headless",
                "--remote-debugging-pipe",
                "SECRETO=1",
            ],
        );
        assert_eq!(
            parse_arguments(&bytes),
            vec!["--headless", "--remote-debugging-pipe"]
        );
    }

    #[test]
    fn a_cut_buffer_gives_nothing_instead_of_failing() {
        assert!(parse_arguments(&[1, 0]).is_empty());
        assert!(parse_arguments(&buffer(0, &[])).is_empty());
    }
}
