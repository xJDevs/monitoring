//! App icons: the `.icns` named in the `.app`'s `Info.plist`, converted once to PNG with `sips` and
//! kept in `~/Library/Caches/monitoring/icons/`.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

use super::bundle_info::info_plist_value;

const ICON_SIZE_PX: &str = "256";
const DEFAULT_ICON_FILE: &str = "AppIcon";

/// The cached PNG of the app's icon, converting it the first time. `None` if it has none.
pub fn icon_png(bundle_path: &str) -> Option<PathBuf> {
    let bundle = Path::new(bundle_path);
    let cache_dir = cache_dir()?;
    let file_name = format!(
        "{}-{ICON_SIZE_PX}.png",
        bundle.file_stem()?.to_string_lossy()
    );
    let png = cache_dir.join(file_name);
    if png.exists() {
        return Some(png);
    }
    let icns = icns_path(bundle)?;
    std::fs::create_dir_all(&cache_dir).ok()?;
    let output = Command::new("sips")
        .args([
            "-s",
            "format",
            "png",
            "--resampleHeightWidthMax",
            ICON_SIZE_PX,
        ])
        .arg(&icns)
        .arg("--out")
        .arg(&png)
        .output()
        .ok()?;
    (output.status.success() && png.exists()).then_some(png)
}

fn icns_path(bundle: &Path) -> Option<PathBuf> {
    let mut file_name = info_plist_value(bundle, "CFBundleIconFile")
        .unwrap_or_else(|| DEFAULT_ICON_FILE.to_string());
    if !file_name.ends_with(".icns") {
        file_name.push_str(".icns");
    }
    let path = bundle.join("Contents/Resources").join(file_name);
    path.exists().then_some(path)
}

fn cache_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join("Library/Caches/monitoring/icons"))
}
