//! Accessibility: every control the registry lists has a name, and Tab moves the keyboard through the window.

use crate::common::{frames, keys};
use crate::qa::crawl::{controls, open_at, routes};
use gpui_kit::TestAppContext;

#[gpui_kit::test]
fn every_control_named(cx: &mut TestAppContext) {
    for route in routes() {
        let d = tempfile::tempdir().unwrap();
        let (_, wcx) = open_at(cx, d.path(), route);
        for c in controls(wcx) {
            assert!(
                !c.label.trim().is_empty(),
                "{:?} on {route:?} has no accessible name",
                c.id
            );
        }
    }
}

/// Tab reaches more than one stop on the notes screen (the fields and the buttons).
#[gpui_kit::test]
fn tab_moves_focus(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (_, wcx) = open_at(cx, d.path(), gpui_stack_app::app::Screen::Notes);
    let mut seen = Vec::new();
    for _ in 0..8 {
        keys(wcx, "tab");
        frames(wcx);
        let focused = wcx.update(|window, cx| window.focused(cx));
        if let Some(f) = focused
            && !seen.contains(&f)
        {
            seen.push(f);
        }
    }
    assert!(seen.len() > 1, "Tab reached {} stops", seen.len());
}
