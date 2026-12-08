//! `sysctlbyname`, the way macOS answers questions about itself by name.

use std::{
    ffi::CStr,
    mem::{self, MaybeUninit},
    ptr,
};

/// A plain value (a number or a C struct) that macOS fills in by name. `None` if it does not.
pub fn read_sysctl<T: Copy>(name: &CStr) -> Option<T> {
    let mut value = MaybeUninit::<T>::uninit();
    let mut size = mem::size_of::<T>();
    // SAFETY: `value` has room for `size` bytes, and `sysctlbyname` writes at most `size`.
    let status = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            value.as_mut_ptr().cast(),
            &mut size,
            ptr::null_mut(),
            0,
        )
    };
    if status != 0 || size != mem::size_of::<T>() {
        return None;
    }
    // SAFETY: macOS answered and filled the whole value.
    Some(unsafe { value.assume_init() })
}
