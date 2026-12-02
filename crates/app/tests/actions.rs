use gpui_kit::{KeyBindingContextPredicate, Keystroke};
use gpui_stack_app::actions::{ACTIONS, FIXED, MENU_BAR, Overrides, fill_keys, find, keys_of};
use std::collections::HashSet;

#[test]
fn ids_are_unique_and_namespaced() {
    let mut seen = HashSet::new();
    for d in ACTIONS {
        assert!(seen.insert(d.id), "{} twice", d.id);
        assert!(d.id.contains('.'), "{} has no namespace", d.id);
    }
}

#[test]
fn every_key_parses_and_no_key_is_bound_twice() {
    let mut seen = HashSet::new();
    for d in ACTIONS {
        KeyBindingContextPredicate::parse(d.context).unwrap();
        for k in d.keys {
            Keystroke::parse_with_os(k, gpui_kit::OperatingSystem::Mac)
                .unwrap_or_else(|_| panic!("{}: {k} doesn't parse", d.id));
            assert!(seen.insert((*k, d.context)), "{k} is bound twice in {}", d.context);
        }
    }
}

#[test]
fn the_menu_bar_names_only_registry_actions() {
    for (_, ids) in MENU_BAR {
        for id in ids.iter().filter(|id| **id != "-") {
            assert!(find(id).is_some(), "the menu bar names {id}");
        }
    }
}

#[test]
fn overrides_replace_defaults_except_the_fixed_ones() {
    let mut o = Overrides::new();
    o.insert("notes.new".into(), vec!["secondary-shift-n".into()]);
    o.insert("app.quit".into(), vec!["f9".into()]);
    o.insert("edit.undo".into(), vec!["not a key".into()]);
    assert_eq!(keys_of(find("notes.new").unwrap(), &o), ["secondary-shift-n"]);
    assert!(FIXED.contains(&"app.quit"));
    assert_eq!(keys_of(find("app.quit").unwrap(), &o), ["secondary-q"]);
    assert_eq!(
        keys_of(find("edit.undo").unwrap(), &o),
        ["secondary-z"],
        "a key that doesn't parse keeps the default"
    );
}

#[test]
fn help_text_names_actions_never_keys() {
    let filled = fill_keys("Press {key:notes.new} now", |id| {
        if id == "notes.new" {
            "⌘N".into()
        } else {
            String::new()
        }
    });
    assert_eq!(filled, "Press `⌘N` now");
}
