//! The crawler: every route drawn, every control on it clicked from a fresh start, every action run there. No
//! panic, the frame draws, Esc brings the notes back, and a library change undoes.

use crate::common::{click, dispatch, frames, start};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use gpui_stack_app::actions::{self, ACTIONS, NewNote};
use gpui_stack_app::app::{GpuiStackApp, Screen, SettingsPage};
use gpui_stack_app::qa::{Control, Kind, noted};

/// Every place the window can be: a new `Screen` or Settings page is a row here (`routes_cover_every_screen`).
#[must_use]
pub fn routes() -> Vec<Screen> {
    let mut all = vec![Screen::Notes];
    all.extend(SettingsPage::ALL.map(Screen::Settings));
    all
}

/// Fails to compile when a `Screen` has no route above.
#[allow(dead_code)]
fn needs(s: Screen) {
    match s {
        Screen::Notes | Screen::Settings(_) => {}
    }
}

#[test]
fn routes_cover_every_screen() {
    assert_eq!(routes().len(), 1 + SettingsPage::ALL.len());
}

/// Actions the crawler doesn't run: each says why.
pub const NEVER_RUN: &[(&str, &str)] = &[("app.quit", "ends the test app")];

/// A window at `route` with one note, so the editor's controls are there too; past the first run's welcome, which
/// `crawl_the_welcome` walks.
pub fn open_at<'a>(
    cx: &'a mut TestAppContext,
    dir: &std::path::Path,
    route: Screen,
) -> (Entity<GpuiStackApp>, &'a mut VisualTestContext) {
    gpui_stack_app::prefs::Prefs {
        welcomed: true,
        ..Default::default()
    }
    .save(dir)
    .unwrap();
    let (view, cx) = start(cx, dir);
    dispatch(cx, NewNote);
    cx.simulate_input("A note");
    frames(cx);
    cx.update(|window, cx| view.update(cx, |app, cx| app.go(route, window, cx)));
    frames(cx);
    (view, cx)
}

pub fn controls(cx: &mut VisualTestContext) -> Vec<Control> {
    frames(cx);
    noted()
}

#[gpui_kit::test]
fn crawl_every_control(cx: &mut TestAppContext) {
    for route in routes() {
        let d = tempfile::tempdir().unwrap();
        let (_, wcx) = open_at(cx, d.path(), route);
        let list = controls(wcx);
        assert!(!list.is_empty(), "{route:?} draws no control");
        for c in list
            .iter()
            .filter(|c| matches!(c.kind, Kind::Button | Kind::Toggle | Kind::Row | Kind::Navigates))
        {
            let d = tempfile::tempdir().unwrap();
            let (view, wcx) = open_at(cx, d.path(), route);
            if !crate::common::clickable(wcx, &c.id) {
                continue;
            }
            click(wcx, c.id.clone());
            if c.kind == Kind::Navigates {
                assert!(
                    wcx.update(|_, cx| view.read(cx).palette.is_none()),
                    "{:?} left an overlay open",
                    c.id
                );
            }
            dispatch(wcx, actions::Back);
            dispatch(wcx, actions::Back);
            assert_eq!(
                wcx.update(|_, cx| view.read(cx).screen),
                Screen::Notes,
                "Esc from {:?}",
                c.id
            );
            // each control gets a window of its own: closed after, or every theme change redraws them all
            wcx.update(|window, _| window.remove_window());
        }
    }
}

#[gpui_kit::test]
fn crawl_every_action(cx: &mut TestAppContext) {
    for route in routes() {
        // one window per route: each action runs from the route, then the window goes back there
        let d = tempfile::tempdir().unwrap();
        let (view, wcx) = open_at(cx, d.path(), route);
        for def in ACTIONS.iter().filter(|d| !NEVER_RUN.iter().any(|(id, _)| *id == d.id)) {
            let before = wcx.update(|_, cx| view.read(cx).notes.notes.clone());
            let depth = wcx.update(|_, cx| view.read(cx).undo.depth().0);
            wcx.update(|window, cx| actions::run(def.id, window, cx));
            frames(wcx);
            dispatch(wcx, actions::Back);
            // a change to the notes undoes back to where it was
            let changed = wcx.update(|_, cx| view.read(cx).undo.depth().0 > depth);
            if changed && def.id != "edit.redo" {
                dispatch(wcx, actions::Undo);
                let after = wcx.update(|_, cx| view.read(cx).notes.notes.clone());
                assert_eq!(after, before, "{} on {route:?} didn't undo", def.id);
            }
            wcx.update(|window, cx| view.update(cx, |app, cx| app.go(route, window, cx)));
            frames(wcx);
        }
    }
}

/// No two controls drawn in one frame share an id: the crawler and UI tests find a control by its id, and a second
/// one with it is unreachable that way (two `?` beside different sections opening the same topic, say). Every route,
/// and the palette open over the notes.
#[gpui_kit::test]
fn control_ids_unique_per_frame(cx: &mut TestAppContext) {
    let mut drawn = Vec::new();
    for route in routes() {
        let d = tempfile::tempdir().unwrap();
        let (_, wcx) = open_at(cx, d.path(), route);
        drawn.push((format!("{route:?}"), controls(wcx)));
    }
    let d = tempfile::tempdir().unwrap();
    let (_, wcx) = open_at(cx, d.path(), Screen::Notes);
    dispatch(wcx, actions::Palette);
    drawn.push(("the palette".into(), controls(wcx)));
    let d = tempfile::tempdir().unwrap();
    let (_, wcx) = open_at(cx, d.path(), Screen::Notes);
    dispatch(wcx, actions::TakeTour);
    drawn.push(("the tour".into(), controls(wcx)));
    let mut found = Vec::new();
    for (place, list) in drawn {
        let mut seen = std::collections::BTreeSet::new();
        for c in list {
            let id = format!("{:?}", c.id);
            if !seen.insert(id.clone()) {
                found.push(format!("{place}: {id}"));
            }
        }
    }
    assert!(found.is_empty(), "ids drawn twice in one frame:\n{}", found.join("\n"));
}

/// The tour from every route: each step's card drawn with its ring, Back, Next and Skip tour clicked, and every way
/// out (Done, Skip tour, Esc) lands on the route it began on with the notes as they were.
#[gpui_kit::test]
fn crawl_the_tour(cx: &mut TestAppContext) {
    let steps = gpui_stack_app::tours::steps_for(gpui_stack_app::app_menu::shown()).len();
    for route in routes() {
        let d = tempfile::tempdir().unwrap();
        let (view, wcx) = open_at(cx, d.path(), route);
        let before = wcx.update(|_, cx| view.read(cx).notes.notes.clone());
        for end in ["tour-next", "tour-skip", "esc"] {
            dispatch(wcx, actions::TakeTour);
            for at in 0..steps {
                let ids: Vec<String> = controls(wcx).iter().map(|c| format!("{:?}", c.id)).collect();
                for id in ["tour-skip", "tour-back", "tour-next"] {
                    assert!(ids.iter().any(|i| i.contains(id)), "step {at} on {route:?} has no {id}");
                }
                assert!(
                    !wcx.update(|_, cx| view.read(cx).tour.as_ref().is_some_and(|t| t.missing)),
                    "step {at}'s control isn't drawn"
                );
                if at > 0 {
                    click(wcx, "tour-back");
                    click(wcx, "tour-next");
                }
                if at + 1 < steps {
                    click(wcx, "tour-next");
                }
            }
            match end {
                "esc" => dispatch(wcx, actions::Back),
                id => click(wcx, id),
            }
            let (screen, touring) = wcx.update(|_, cx| (view.read(cx).screen, view.read(cx).tour.is_some()));
            assert!(!touring, "{end} on {route:?} left the tour up");
            assert_eq!(screen, route, "{end} came back elsewhere");
        }
        assert_eq!(wcx.update(|_, cx| view.read(cx).notes.notes.clone()), before);
    }
}

/// The ☰ menu from every route (where there is one): it opens, lists its rows, each named, and Esc closes it.
#[gpui_kit::test]
fn crawl_the_menu(cx: &mut TestAppContext) {
    if !gpui_stack_app::app_menu::shown() {
        return;
    }
    for route in routes() {
        let d = tempfile::tempdir().unwrap();
        let (view, wcx) = open_at(cx, d.path(), route);
        dispatch(wcx, actions::AppMenu);
        let rows = gpui_stack_app::qa::noted_menu();
        assert!(!rows.is_empty(), "{route:?}: the menu lists nothing");
        assert!(
            rows.iter()
                .all(|c| c.kind == Kind::MenuItem && !c.label.trim().is_empty())
        );
        dispatch(wcx, actions::Back);
        assert!(wcx.update(|_, cx| view.read(cx).app_menu.is_none()), "Esc on {route:?}");
        assert_eq!(wcx.update(|_, cx| view.read(cx).screen), route);
    }
}

/// The first run's welcome over the notes: each of its controls clicked from a fresh start, then Esc brings the notes
/// back with nothing changed in them.
#[gpui_kit::test]
fn crawl_the_welcome(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (_, wcx) = start(cx, d.path());
    let list: Vec<Control> = controls(wcx)
        .into_iter()
        .filter(|c| format!("{:?}", c.id).contains("welcome-"))
        .collect();
    assert!(list.len() >= 5, "the welcome draws {} controls", list.len());
    for c in list {
        let d = tempfile::tempdir().unwrap();
        let (view, wcx) = start(cx, d.path());
        click(wcx, c.id.clone());
        dispatch(wcx, actions::Back);
        dispatch(wcx, actions::Back);
        let (screen, notes) = wcx.update(|_, cx| (view.read(cx).screen, view.read(cx).notes.notes.len()));
        assert_eq!((screen, notes), (Screen::Notes, 0), "after {:?}", c.id);
        wcx.update(|window, _| window.remove_window());
    }
}
