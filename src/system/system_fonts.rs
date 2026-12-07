//! The Mac's own font, so the window feels like a Mac app: Helvetica Neue, which ships with macOS
//! with its regular, medium and bold faces in one file.

use std::sync::Arc;

const HELVETICA_NEUE_PATH: &str = "/System/Library/Fonts/HelveticaNeue.ttc";

/// The faces inside `HelveticaNeue.ttc` that the window uses, by their index in the file.
pub const REGULAR_FACE: u32 = 0;
pub const MEDIUM_FACE: u32 = 10;
pub const BOLD_FACE: u32 = 1;

/// The bytes of Helvetica Neue, shared between its faces. `None` if this Mac does not have it.
pub fn helvetica_neue() -> Option<Arc<Vec<u8>>> {
    std::fs::read(HELVETICA_NEUE_PATH).ok().map(Arc::new)
}
