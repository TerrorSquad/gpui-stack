//! `<data>/prefs.json`: the appearance, key overrides, the update check's switch, and the welcome and hints put away.
//! Unknown keys a later version wrote are kept; a file that doesn't parse is reported and left alone, never written
//! over with defaults.

use crate::actions::Overrides;
use crate::look::Look;
use gpui_stack_core::store::{self, StoreError};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Prefs {
    pub appearance: Look,
    /// Key overrides by action id (ADR 0004).
    pub keys: Overrides,
    /// The update check, off by default (and absent while `update::ENABLED` is false).
    pub check_updates: bool,
    /// The version that last ran: a newer one shows the "Updated to" card once (`update::updated`).
    pub last_version: Option<String>,
    /// The first-run welcome was put away (Start or Take the tour).
    pub welcomed: bool,
    /// The first-time hints put away with **Got it** (`hints::HINTS` ids); **Show tips again** empties it.
    pub hints_seen: Vec<String>,
    /// Kept as they were: keys this version doesn't know.
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

impl Prefs {
    #[must_use]
    pub fn path(data: &Path) -> PathBuf {
        data.join("prefs.json")
    }

    pub fn load(data: &Path) -> Result<Prefs, StoreError> {
        Ok(store::read_json(&Self::path(data))?.unwrap_or_default())
    }

    pub fn save(&self, data: &Path) -> Result<(), StoreError> {
        store::write_json(&Self::path(data), self)
    }
}
