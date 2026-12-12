use gpui_kit::{KeyBindingContextPredicate, Keystroke};
use gpui_stack_app::actions::{
    ACTIONS, APP_KEYS, MENU_BAR, Overrides, fill_keys, find, is_app_key, is_field_key, is_fixed, keys_of, same_key,
};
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
    assert!(is_fixed("app.quit"));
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

#[test]
fn fixed_actions_hold_app_keys() {
    for d in ACTIONS.iter().filter(|d| is_fixed(d.id)) {
        assert!(
            d.keys.iter().any(|k| is_app_key(k)),
            "{} is fixed but holds no APP_KEYS key",
            d.id
        );
    }
    for k in APP_KEYS {
        assert!(
            ACTIONS
                .iter()
                .any(|d| is_fixed(d.id) && d.keys.iter().any(|d| same_key(d, k))),
            "{k} is an app key no fixed action holds"
        );
    }
}

#[test]
fn overrides_never_take_app_or_field_keys() {
    let mut o = Overrides::new();
    o.insert("notes.new".into(), vec!["secondary-q".into()]);
    o.insert("notes.search".into(), vec!["backspace".into()]);
    assert!(is_field_key("backspace") && !is_field_key("secondary-shift-n"));
    assert_eq!(
        keys_of(find("notes.new").unwrap(), &o),
        ["secondary-n"],
        "an app key is refused"
    );
    assert_eq!(
        keys_of(find("notes.search").unwrap(), &o),
        ["secondary-f"],
        "a field key is refused"
    );
}
