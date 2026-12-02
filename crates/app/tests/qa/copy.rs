//! The copy lint over the registry's labels, Help and What's new: sentence case, `…` exactly for an action that
//! opens a dialog, and none of the banned words. Strings built at runtime (errors, toasts) are kept to the same
//! words by hand.

use gpui_stack_app::actions::ACTIONS;
use gpui_stack_app::help::{TOPICS, WHATS_NEW};

/// Words that keep their capital inside a label: names. Each with its reason.
pub const PROPER: &[(&str, &str)] = &[("GPUI", "a product name"), ("Stack", "part of the app's name")];

/// Words never used, with what to say instead.
pub const BANNED: &[(&str, &str)] = &[
    ("click here", "name the thing"),
    ("please", "say what happens"),
    ("successfully", "say what happened"),
    ("invalid", "say what is wrong"),
    ("error occurred", "say what went wrong"),
];

fn sentence_case(label: &str) -> Result<(), String> {
    for (i, word) in label.split_whitespace().enumerate() {
        let first = word.chars().next().unwrap_or(' ');
        if i > 0 && first.is_uppercase() && !PROPER.iter().any(|(p, _)| *p == word) {
            return Err(format!("{label:?}: “{word}” is capitalised"));
        }
        if i == 0 && first.is_lowercase() {
            return Err(format!("{label:?} starts in lower case"));
        }
    }
    Ok(())
}

#[test]
fn labels_are_sentence_case() {
    for d in ACTIONS {
        sentence_case(d.label).unwrap();
    }
    for t in TOPICS {
        sentence_case(t.title).unwrap();
    }
}

#[test]
fn ellipsis_exactly_for_dialogs() {
    for d in ACTIONS {
        assert_eq!(d.label.ends_with('…'), d.opens_dialog, "{}", d.id);
        assert!(!d.label.ends_with("..."), "{}: three dots, not …", d.id);
    }
}

#[test]
fn no_banned_words() {
    let texts = ACTIONS
        .iter()
        .flat_map(|d| [d.label, d.description])
        .chain(TOPICS.iter().flat_map(|t| [t.title, t.body]))
        .chain(WHATS_NEW.iter().flat_map(|(_, lines)| lines.iter().copied()));
    for text in texts {
        let lower = text.to_lowercase();
        for (word, instead) in BANNED {
            assert!(!lower.contains(word), "{text:?} says “{word}”: {instead}");
        }
    }
}
