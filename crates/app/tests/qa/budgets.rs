//! Click budgets: each user task is a walk of steps run in the test window, counted, and held to its row in
//! `tools/qa/budgets.toml`. A new task gets a walk here and a row there.

use crate::common::{click, frames, keys, sec, start, titles};
use gpui_kit::TestAppContext;
use gpui_stack_app::look::ThemePref;
use std::collections::BTreeMap;

#[derive(serde::Deserialize)]
struct Budget {
    clicks: usize,
    keys: usize,
}

enum Step {
    Click(&'static str),
    Key(String),
    Type(&'static str),
}

fn walks() -> Vec<(&'static str, Vec<Step>)> {
    vec![
        (
            "add-a-note",
            vec![Step::Key(sec("n")), Step::Type("Milk"), Step::Key("enter".into())],
        ),
        ("find-a-note", vec![Step::Key(sec("f")), Step::Type("Milk")]),
        (
            "change-the-theme",
            vec![Step::Click("nav-settings"), Step::Click("theme-Dark")],
        ),
        // from the first run's welcome to the tour's last step: Enter goes on, and ends it on the last
        ("take-the-tour", {
            let steps = gpui_stack_app::tours::steps_for(gpui_stack_app::app_menu::shown()).len();
            let mut walk = vec![Step::Click("welcome-tour")];
            walk.extend((0..steps).map(|_| Step::Key("enter".into())));
            walk
        }),
    ]
}

fn budgets() -> BTreeMap<String, Budget> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/qa/budgets.toml")).unwrap();
    toml::from_str(&text).unwrap()
}

#[test]
fn every_walk_has_a_budget() {
    let b = budgets();
    for (name, _) in walks() {
        assert!(b.contains_key(name), "{name} has no row in tools/qa/budgets.toml");
    }
}

#[gpui_kit::test]
fn click_budgets_hold(cx: &mut TestAppContext) {
    let b = budgets();
    for (name, steps) in walks() {
        let d = tempfile::tempdir().unwrap();
        let (view, wcx) = start(cx, d.path());
        let (mut clicks, mut presses) = (0, 0);
        for step in steps {
            match step {
                Step::Click(id) => {
                    click(wcx, id);
                    clicks += 1;
                }
                Step::Key(k) => {
                    keys(wcx, &k);
                    presses += 1;
                }
                Step::Type(t) => {
                    wcx.simulate_input(t);
                    frames(wcx);
                }
            }
        }
        // each walk reaches its goal
        match name {
            "add-a-note" => assert_eq!(titles(&view, wcx), ["Milk"]),
            "find-a-note" => assert!(wcx.update(|_, cx| view.read(cx).search.read(cx).value() == "Milk")),
            "change-the-theme" => assert_eq!(
                wcx.update(|_, cx| view.read(cx).prefs.appearance.theme),
                ThemePref::Dark
            ),
            "take-the-tour" => {
                assert!(wcx.update(|_, cx| view.read(cx).tour.is_none() && view.read(cx).prefs.welcomed));
            }
            other => panic!("{other} has no goal"),
        }
        let budget = &b[name];
        assert!(
            clicks <= budget.clicks,
            "{name}: {clicks} clicks, budget {}",
            budget.clicks
        );
        assert!(presses <= budget.keys, "{name}: {presses} keys, budget {}", budget.keys);
    }
}
