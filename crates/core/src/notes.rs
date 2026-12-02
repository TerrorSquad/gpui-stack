//! The example domain: notes with a title and a body, kept in `<data>/notes.json`. Replace this module with your
//! own domain; keep the shape: plain data, a pure search, changes only through `edits::Edit`.

use crate::store::{self, StoreError};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    pub title: String,
    pub body: String,
    /// Milliseconds since the epoch, for sorting; the caller passes the clock in.
    pub updated: u64,
}

/// Every note, newest first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notes {
    pub notes: Vec<Note>,
    pub next_id: u64,
}

impl Notes {
    #[must_use]
    pub fn path(data: &Path) -> PathBuf {
        data.join("notes.json")
    }

    /// The notes in `data`; none yet is an empty store.
    pub fn load(data: &Path) -> Result<Notes, StoreError> {
        Ok(store::read_json(&Self::path(data))?.unwrap_or_default())
    }

    pub fn save(&self, data: &Path) -> Result<(), StoreError> {
        store::write_json(&Self::path(data), self)
    }

    #[must_use]
    pub fn get(&self, id: u64) -> Option<&Note> {
        self.notes.iter().find(|n| n.id == id)
    }

    /// A fresh id, never one used before in this store.
    pub fn take_id(&mut self) -> u64 {
        self.next_id = self.next_id.max(self.notes.iter().map(|n| n.id + 1).max().unwrap_or(0));
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// The notes matching `query`: every word (case-insensitive) in the title or body. An empty query is all.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<&Note> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        let mut hits: Vec<&Note> = self
            .notes
            .iter()
            .filter(|n| {
                let text = format!("{} {}", n.title, n.body).to_lowercase();
                words.iter().all(|w| text.contains(w.as_str()))
            })
            .collect();
        hits.sort_by(|a, b| b.updated.cmp(&a.updated).then(b.id.cmp(&a.id)));
        hits
    }
}
