//! Reachability: every action can be found. Each is listed in the palette (or in `palette::NOT_LISTED` with a key),
//! and on each screen it `applies` to, something there handles it (so the palette and its key work there).

use crate::qa::crawl::open_at;
use gpui_kit::TestAppContext;
use gpui_stack_app::actions::{ACTIONS, ScreenKind, available};
use gpui_stack_app::app::{Screen, SettingsPage};
use gpui_stack_app::palette::NOT_LISTED;

/// Actions allowed out of reach of where they apply, each with its reason.
pub const BURIED_OK: &[(&str, &str)] = &[];

#[test]
fn every_action_listed_or_keyed() {
    for d in ACTIONS {
        assert!(
            !NOT_LISTED.contains(&d.id) || !d.keys.is_empty(),
            "{} is out of the palette and has no key",
            d.id
        );
    }
}

#[gpui_kit::test]
fn nothing_buried(cx: &mut TestAppContext) {
    for (kind, route) in [
        (ScreenKind::Notes, Screen::Notes),
        (ScreenKind::Settings, Screen::Settings(SettingsPage::Appearance)),
    ] {
        let d = tempfile::tempdir().unwrap();
        let (_, wcx) = open_at(cx, d.path(), route);
        let here: Vec<&str> = wcx.update(|window, cx| available(window, cx).iter().map(|d| d.id).collect());
        for def in ACTIONS.iter().filter(|d| d.applies.contains(&kind)) {
            // the ☰ menu exists only where there is no menu bar
            if BURIED_OK.iter().any(|(id, _)| *id == def.id)
                || (def.id == gpui_stack_app::app_menu::ACTION && !gpui_stack_app::app_menu::shown())
            {
                continue;
            }
            assert!(
                here.contains(&def.id),
                "{} applies on {route:?} but nothing there handles it",
                def.id
            );
        }
    }
}
