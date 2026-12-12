//! The website's pages the window opens in the browser (ADR 0007): the guide (`docs/guide/*.md`, built into `site/`
//! by `tools/site.py`) and What's new. One click, one page, only under `PREFIX`; the app itself requests nothing.

use gpui_kit::App;

/// Where the site lives (`pages.yml`): every address the window opens starts with it. `tools/rename.sh` rewrites it
/// from the repository you give it; a custom domain replaces it here and in `tools/site.py`'s `BASE`.
pub const PREFIX: &str = "https://terrorsquad.github.io/gpui-stack/";

/// The guide's pages, one per `docs/guide/<page>.md` (`guide_links_exist`).
pub const GUIDE: &[&str] = &[
    "appearance",
    "getting-started",
    "index",
    "keyboard",
    "notes",
    "searching",
    "undo",
];

/// The address of `page`: a `GUIDE` page, or `whats-new`; an anchor after `#` (a version, a heading) is kept when it
/// is plain (letters, digits, `.`, `-`). `None` for anything else.
#[must_use]
pub fn url(page: &str) -> Option<String> {
    let (name, anchor) = page.split_once('#').unwrap_or((page, ""));
    let path = match name {
        "whats-new" => "whats-new.html".to_owned(),
        "index" => "guide/".to_owned(),
        _ if GUIDE.contains(&name) => format!("guide/{name}.html"),
        _ => return None,
    };
    if !anchor
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
    {
        return None;
    }
    let hash = if anchor.is_empty() { "" } else { "#" };
    Some(format!("{PREFIX}{path}{hash}{anchor}"))
}

/// Opens `page` in the browser: the one way the window reaches the site. Nothing for a page `url` doesn't know.
/// Says whether it opened.
pub fn open(page: &str, cx: &mut App) -> bool {
    let Some(url) = url(page) else { return false };
    cx.open_url(&url);
    true
}
