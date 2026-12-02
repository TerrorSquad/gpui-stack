//! Where the app keeps its files: `GPUI_STACK_DATA_DIR`, else the platform's data folder. Pure: the environment is
//! passed in, so tests never touch the real one.

use std::path::PathBuf;

/// The data folder: `<PREFIX>DATA_DIR`, else `$XDG_DATA_HOME/<slug>` or `~/.local/share/<slug>` on Linux and
/// `~/Library/Application Support/<slug>` on macOS. `None` without a home.
#[must_use]
pub fn data_dir(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if let Some(dir) = env(&format!("{}DATA_DIR", crate::ENV_PREFIX)).filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let home = env("HOME").filter(|h| !h.is_empty()).map(PathBuf::from);
    let base = if cfg!(target_os = "macos") {
        home?.join("Library/Application Support")
    } else if let Some(xdg) = env("XDG_DATA_HOME").filter(|d| d.starts_with('/')) {
        PathBuf::from(xdg)
    } else {
        home?.join(".local/share")
    };
    Some(base.join(crate::APP_SLUG))
}
