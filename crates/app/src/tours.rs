//! The guided tour: a few steps over Show me's anchors, each going to its place and ringing one control with a card
//! beside it. Data only, pure: `tour_view.rs` draws the scrim and the card, the app keeps the tour (memory only,
//! nothing saved) and Show me does the going and the ringing.
//!
//! A body is Markdown, keys named through `{key:…}` (never written out, so a step follows the keys bound now). No
//! `**bold**`: a step's control is the ring itself.

use crate::showme::Place;

/// The most steps a tour shows on one system: a look around, not a course.
pub const MAX_STEPS: usize = 7;

#[derive(Debug)]
pub struct Step {
    /// Where its control is: Show me goes there.
    pub place: Place,
    /// The Show me anchor the ring goes round.
    pub anchor: &'static str,
    pub title: &'static str,
    /// Markdown, keys as `{key:<action id>}`.
    pub body: &'static str,
    /// Only where the ☰ menu is drawn (`app_menu::shown`).
    pub menu_only: bool,
}

const fn step(place: Place, anchor: &'static str, title: &'static str, body: &'static str) -> Step {
    Step {
        place,
        anchor,
        title,
        body,
        menu_only: false,
    }
}

/// The tour (`app.tour`, the welcome's **Take the tour**).
pub static STEPS: &[Step] = &[
    step(
        Place::Notes,
        "nav-notes",
        "Your notes",
        "Every note you keep is listed here. {key:app.notes} brings you back from anywhere.",
    ),
    step(
        Place::Notes,
        "search",
        "Searching",
        "Type a few words to narrow the list as you type. {key:notes.search} puts the cursor here.",
    ),
    step(
        Place::Notes,
        "new-note",
        "A new note",
        "{key:notes.new} starts one, and it is saved as you go. {key:edit.undo} takes back the last change.",
    ),
    step(
        Place::Notes,
        "nav-settings",
        "Settings",
        "The theme, the accent, the text size and the keys bound to each action.",
    ),
    step(
        Place::Notes,
        "nav-help",
        "Help",
        "The guide opens in your browser. {key:app.palette} finds any action by name.",
    ),
    Step {
        place: Place::Notes,
        anchor: crate::app_menu::BUTTON,
        title: "The menu",
        body: "Every command is in this menu too, with its keys beside it. {key:app.menu} opens it.",
        menu_only: true,
    },
];

/// The steps this system shows: `menu` is whether it draws the ☰ menu (`app_menu::shown`).
#[must_use]
pub fn steps_for(menu: bool) -> Vec<&'static Step> {
    STEPS.iter().filter(|s| menu || !s.menu_only).collect()
}

/// "2 of 6": where the card is in the tour.
#[must_use]
pub fn progress(at: usize, of: usize) -> String {
    format!("{} of {of}", at + 1)
}
