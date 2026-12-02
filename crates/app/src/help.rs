//! Help as data: topics with Markdown-ish bodies, searched in the window, and `WHATS_NEW`. Every user-visible change
//! adds a `WHATS_NEW` line; every change that adds, renames or moves a control updates its topic. A screen label a
//! topic names is `**bold**` in its body. Keys are never written out: `{key:<action id>}` is filled with the keys
//! bound now (`actions::fill_keys`).

pub struct Topic {
    /// Stable: `help:<id>` links name it.
    pub id: &'static str,
    pub title: &'static str,
    pub body: &'static str,
}

pub const TOPICS: &[Topic] = &[
    Topic {
        id: "start",
        title: "Getting started",
        body: "Your notes are on **Notes**. Press {key:notes.new} for a new one, type its title and text, and it is \
               saved as you go. Everything the app can do is in the command palette: {key:app.palette}.",
    },
    Topic {
        id: "notes",
        title: "Notes",
        body: "Pick a note on the left to open it. **New note** starts one, **Delete note** removes the open one \
               ({key:notes.delete}); undo brings it back.",
    },
    Topic {
        id: "search",
        title: "Searching",
        body: "Type in the search box ({key:notes.search}) to show only the notes with every word you typed, in \
               the title or the text.",
    },
    Topic {
        id: "undo",
        title: "Undo and redo",
        body: "Every change can be taken back: {key:edit.undo} undoes, {key:edit.redo} redoes. The history lasts \
               until you quit.",
    },
    Topic {
        id: "appearance",
        title: "Appearance",
        body: "**Settings** has the theme, the accent colour and the text size. {key:app.zoom_in} and \
               {key:app.zoom_out} zoom the whole window; {key:app.zoom_reset} goes back to actual size.",
    },
    Topic {
        id: "keys",
        title: "Keys",
        body: "Every action and its keys are listed below. To change a key, add it to `keys` in `prefs.json`, by \
               the action's id.",
    },
];

/// One plain line per user-visible change, one entry per date, newest first.
pub const WHATS_NEW: &[(&str, &[&str])] = &[(
    "2026-12-02",
    &["The first version: notes with search, undo, a command palette, themes and zoom."],
)];

#[must_use]
pub fn topic(id: &str) -> Option<&'static Topic> {
    TOPICS.iter().find(|t| t.id == id)
}

/// Topics whose title or body has every word of `query` (case-insensitive); all of them for an empty query.
#[must_use]
pub fn search(query: &str) -> Vec<&'static Topic> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    TOPICS
        .iter()
        .filter(|t| {
            let text = format!("{} {}", t.title, t.body).to_lowercase();
            words.iter().all(|w| text.contains(w.as_str()))
        })
        .collect()
}

/// The labels a body names in `**bold**`.
#[must_use]
pub fn named_labels(body: &str) -> Vec<&str> {
    body.split("**").skip(1).step_by(2).collect()
}
