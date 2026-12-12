//! The update check, off until you turn it on: `ENABLED` is false, so nothing asks the network. When the repository
//! is public, set `ENABLED`, point `RELEASES_URL` at it, and give the app a fetch (an HTTP client of your choosing:
//! the core names none). The pure parts are here and tested: the release answer, the version comparison and the
//! schedule.
//!
//! Rules kept from the app this came from: only on an explicit setting (off by default) or **Check now**; one GET of
//! `RELEASES_URL` on `ALLOWED_HOST`, nothing personal in it, a size cap; never downloads or installs anything.

use semver::Version;
use serde::Deserialize;

/// The switch: false ships no update check at all.
pub const ENABLED: bool = false;
/// GitHub's latest release for the repository.
pub const RELEASES_URL: &str = "https://api.github.com/repos/TerrorSquad/gpui-stack/releases/latest";
pub const ALLOWED_HOST: &str = "api.github.com";
/// The answer is read up to this size; a bigger one is refused.
pub const MAX_ANSWER: usize = 256 << 10;
/// A scheduled check runs when the last one is older than this.
pub const EVERY_MS: u64 = 24 * 60 * 60 * 1000;

/// A newer release than the running one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Newer {
    pub version: Version,
    /// Its release page, shown only when it is on the repository's own releases.
    pub page: Option<String>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

/// What the releases answer says against `running`: a newer release, or none (drafts, pre-releases, a bad tag or a
/// bad answer are none).
#[must_use]
pub fn newer(answer: &[u8], running: &str) -> Option<Newer> {
    if answer.len() > MAX_ANSWER {
        return None;
    }
    let r: Release = serde_json::from_slice(answer).ok()?;
    if r.draft || r.prerelease {
        return None;
    }
    let version = Version::parse(r.tag_name.trim_start_matches('v')).ok()?;
    let running = Version::parse(running).ok()?;
    let prefix = "https://github.com/TerrorSquad/gpui-stack/releases/";
    let page = r.html_url.filter(|u| u.starts_with(prefix));
    (version > running).then_some(Newer { version, page })
}

/// Whether a scheduled check is due: on, and the last one (ms since the epoch) is older than `EVERY_MS`.
#[must_use]
pub fn due(enabled: bool, on: bool, last: Option<u64>, now: u64) -> bool {
    enabled && on && last.is_none_or(|l| now.saturating_sub(l) >= EVERY_MS)
}

/// Whether `running` is newer than `last`, the version the app last ran (`prefs.json` `lastVersion`): the "Updated
/// to" card is due. Never on a first run (`None`), a version that doesn't read or a downgrade.
#[must_use]
pub fn updated(last: Option<&str>, running: &str) -> bool {
    match (last.and_then(|l| Version::parse(l).ok()), Version::parse(running)) {
        (Some(last), Ok(running)) => running > last,
        _ => false,
    }
}
