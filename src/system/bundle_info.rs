//! Values from an app's `Info.plist`, read with `plutil`.

use std::{path::Path, process::Command};

/// The text value of `key`, like `CFBundleIdentifier`. `None` if the app does not have it.
pub fn info_plist_value(bundle: &Path, key: &str) -> Option<String> {
    let output = Command::new("/usr/bin/plutil")
        .args(["-extract", key, "raw", "-o", "-"])
        .arg(bundle.join("Contents/Info.plist"))
        .output()
        .ok()?;
    let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (output.status.success() && !value.is_empty()).then_some(value)
}
