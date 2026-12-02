use gpui_stack_app::actions::find;
use gpui_stack_app::help::{TOPICS, WHATS_NEW, named_labels, search};

/// Every `{key:<id>}` in Help names a registry action, and no body writes a key out.
#[test]
fn keys_named_from_registry() {
    for t in TOPICS {
        for part in t.body.split("{key:").skip(1) {
            let id = part.split('}').next().unwrap();
            assert!(find(id).is_some(), "topic {} names {id}", t.id);
        }
        for written in ["Ctrl+", "⌘", "cmd-", "ctrl-"] {
            assert!(!t.body.contains(written), "topic {} writes a key out ({written})", t.id);
        }
    }
}

#[test]
fn whats_new_is_newest_first() {
    let dates: Vec<_> = WHATS_NEW.iter().map(|(d, _)| *d).collect();
    let mut sorted = dates.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(dates, sorted);
    sorted.dedup();
    assert_eq!(dates.len(), sorted.len(), "one entry per date");
}

#[test]
fn search_finds_by_every_word() {
    assert_eq!(search("").len(), TOPICS.len());
    assert!(search("undo history").iter().any(|t| t.id == "undo"));
    assert!(search("nothing like this").is_empty());
}

#[test]
fn bold_is_only_for_labels() {
    assert_eq!(named_labels("a **Notes** b **New note**"), ["Notes", "New note"]);
}
