//! The window's icons: gpui-kit's default bundle plus the few extra Lucide icons the app names. Every window must
//! register `AppAssets` (`main.rs`, `tests/smoke.rs`), or each icon, the checkbox tick among them, draws blank.

use gpui_kit::assets::{Assets, icon_assets};
use gpui_kit::{AssetSource, Result, SharedString};
use std::borrow::Cow;

icon_assets!(
    Extras,
    [StickyNote, Undo, Redo, Trash, Keyboard, CircleQuestionMark, Plus, Info]
);

/// Every icon path the app draws, so `app_assets_load_every_named_icon` catches one added without its SVG.
pub const USED: &[&str] = &[
    "icons/sticky-note.svg",
    "icons/undo.svg",
    "icons/redo.svg",
    "icons/trash.svg",
    "icons/keyboard.svg",
    "icons/circle-question-mark.svg",
    "icons/plus.svg",
    "icons/info.svg",
    "icons/search.svg",
    "icons/settings.svg",
    "icons/check.svg",
    "icons/menu.svg",
    "icons/book-open.svg",
];

pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match Extras.load(path)? {
            Some(svg) => Ok(Some(svg)),
            None => Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut all = Extras.list(path)?;
        all.extend(Assets.list(path)?);
        all.sort();
        all.dedup();
        Ok(all)
    }
}
