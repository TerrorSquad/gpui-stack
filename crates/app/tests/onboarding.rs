//! The first run and finding your way: the welcome with the defaults, the first-time hint and Show me's ring, the tour
//! (scrim, card, keys, back where it began) and the ☰ menu on Linux.

use crate::common::{click, dispatch, keys, start};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Bounds, Entity, TestAppContext, VisualTestContext, point, px, size};
use gpui_stack_app::actions::{self, AppMenu, Back, MENU_BAR, ShowTips, TakeTour};
use gpui_stack_app::app::{GpuiStackApp, Screen, SettingsPage};
use gpui_stack_app::look::ThemePref;
use gpui_stack_app::prefs::Prefs;
use gpui_stack_app::showme::{self, Placed, Seen};
use gpui_stack_app::tour_view::{GAP, card_at};
use gpui_stack_app::{app_menu, hints, tours};
use std::path::Path;

fn exists(cx: &mut VisualTestContext, id: &'static str) -> bool {
    cx.update(|window, _| window.try_find(id).is_some())
}

/// A window past the welcome (as after its Start), the hints still to come.
fn past_welcome<'a>(cx: &'a mut TestAppContext, dir: &Path) -> (Entity<GpuiStackApp>, &'a mut VisualTestContext) {
    let (view, wcx) = start(cx, dir);
    click(wcx, "welcome-start");
    (view, wcx)
}

fn ring_drawn() -> bool {
    showme::with_anchors(|a| a.ring.is_some())
}

#[test]
fn seen_rings_or_misses() {
    let b = |y: f32| Bounds::new(point(px(10.), px(y)), size(px(100.), px(40.)));
    let shown = Placed {
        bounds: b(100.),
        visible: b(100.),
    };
    assert!(matches!(showme::seen(Some(shown)), Seen::Ring(r) if r.contains(&point(px(8.), px(98.)))));
    assert_eq!(showme::seen(None), Seen::Missing);
    let clipped = Placed {
        bounds: b(500.),
        visible: Bounds::default(),
    };
    assert_eq!(showme::seen(Some(clipped)), Seen::Missing);
}

/// The card sits on the first side with room, inside the window and clear of the ring; in the middle with none.
#[test]
fn card_beside_ring() {
    let b = |x: f32, y: f32, w: f32, h: f32| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
    let window = size(px(1024.), px(700.));
    let card = size(px(360.), px(220.));
    let inside = |p: gpui_kit::Point<gpui_kit::Pixels>| {
        let c = Bounds::new(p, card);
        c.left() >= GAP && c.top() >= GAP && c.right() <= px(1024.) - GAP && c.bottom() <= px(700.) - GAP
    };
    // a sidebar row: to its right, level with it
    let row = b(8., 600., 200., 32.);
    let at = card_at(Some(row), card, window);
    assert_eq!(at.x, px(220.));
    assert!(inside(at) && !Bounds::new(at, card).intersects(&row), "{at:?}");
    // a wide box at the top: below it
    let wide = b(250., 60., 760., 150.);
    let at = card_at(Some(wide), card, window);
    assert_eq!(at.y, px(222.));
    assert!(inside(at) && !Bounds::new(at, card).intersects(&wide));
    // no room anywhere: kept in the window
    assert!(inside(card_at(Some(b(0., 0., 1024., 700.)), card, window)));
    // no ring: the middle
    assert_eq!(card_at(None, card, window), point(px(332.), px(240.)));
}

/// The tour is a look around: few steps, no bold (the ring is the label), the ☰ step only where the menu is, and
/// every `{key:…}` in it and in the hints names a registry action.
#[test]
fn tour_and_hints_text() {
    assert_eq!(tours::progress(1, 6), "2 of 6");
    assert!(tours::steps_for(true).len() <= tours::MAX_STEPS);
    assert_eq!(tours::steps_for(false).len() + 1, tours::steps_for(true).len());
    let texts = tours::STEPS
        .iter()
        .map(|s| s.body)
        .chain(hints::HINTS.iter().map(|h| h.text));
    for text in texts {
        assert!(!text.contains("**"), "{text}");
        let mut rest = text;
        while let Some(at) = rest.find("{key:") {
            let end = rest[at..].find('}').unwrap();
            let id = &rest[at + 5..at + end];
            assert!(actions::find(id).is_some(), "{text}: {id}");
            rest = &rest[at + end..];
        }
    }
    assert_eq!(hints::for_screen(&Screen::Notes).map(|h| h.id), Some("notes"));
    assert_eq!(hints::for_screen(&Screen::Settings(SettingsPage::Keys)), None);
}

#[test]
fn menu_not_on_a_mac() {
    assert!(!app_menu::shown_on(gpui_kit::OperatingSystem::Mac));
    assert!(app_menu::shown_on(gpui_kit::OperatingSystem::Linux));
}

/// Every anchor the tour and the hints ring is drawn where they ring it.
#[gpui_kit::test]
fn anchors_are_drawn(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let _window = past_welcome(cx, d.path());
    let placed: Vec<&str> = showme::with_anchors(|a| a.placed.keys().copied().collect());
    for step in tours::steps_for(app_menu::shown()) {
        assert_eq!(step.place, showme::Place::Notes);
        assert!(placed.contains(&step.anchor), "{} isn't drawn", step.anchor);
    }
    for h in hints::HINTS {
        assert!(placed.contains(&h.anchor), "{} isn't drawn", h.anchor);
    }
}

/// A first run shows the welcome (and no hint under it); its choices change the look, Start puts it away for good,
/// and nothing is written until then.
#[gpui_kit::test]
fn welcome_shows_the_defaults(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (view, wcx) = start(cx, d.path());
    assert!(exists(wcx, "welcome"));
    assert!(!exists(wcx, "hint"), "the hint waits for the welcome");
    assert!(!Prefs::path(d.path()).exists(), "showing it writes nothing");
    click(wcx, "welcome-theme-dark");
    assert_eq!(
        wcx.update(|_, cx| view.read(cx).prefs.appearance.theme),
        ThemePref::Dark
    );
    click(wcx, "welcome-start");
    assert!(!exists(wcx, "welcome"));
    assert!(exists(wcx, "hint"));
    assert!(Prefs::load(d.path()).unwrap().welcomed);
    let (_, wcx) = start(cx, d.path());
    assert!(!exists(wcx, "welcome"), "once only");
}

#[gpui_kit::test]
fn welcome_takes_the_tour(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (view, wcx) = start(cx, d.path());
    click(wcx, "welcome-tour");
    assert!(wcx.update(|_, cx| view.read(cx).tour.is_some()));
    assert!(Prefs::load(d.path()).unwrap().welcomed);
}

/// The hint shows until Got it; Show me rings its control; Show tips again brings it back.
#[gpui_kit::test]
fn hint_shows_once_then_remembered(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (view, wcx) = past_welcome(cx, d.path());
    assert!(exists(wcx, "hint"));
    click(wcx, "hint-show-me");
    assert_eq!(wcx.update(|_, cx| view.read(cx).ring.map(|r| r.id)), Some("new-note"));
    assert!(ring_drawn());
    // a key takes the ring away
    keys(wcx, "shift");
    assert!(wcx.update(|_, cx| view.read(cx).ring.is_none()));
    click(wcx, "hint-got-it");
    assert!(!exists(wcx, "hint"));
    assert_eq!(Prefs::load(d.path()).unwrap().hints_seen, ["notes"]);
    let (view, wcx) = start(cx, d.path());
    assert!(!exists(wcx, "hint"));
    dispatch(wcx, ShowTips);
    assert!(exists(wcx, "hint"));
    assert!(wcx.update(|_, cx| view.read(cx).prefs.hints_seen.is_empty()));
}

/// The tour goes to its place and rings each step's control, takes every click, follows the keys, writes nothing,
/// and ends where it began with Done, Skip tour or Esc.
#[gpui_kit::test]
fn tour_walks_and_ends_where_it_began(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (view, wcx) = start(cx, d.path());
    let keys_page = Screen::Settings(SettingsPage::Keys);
    wcx.update(|window, cx| view.update(cx, |a, cx| a.go(keys_page, window, cx)));
    dispatch(wcx, TakeTour);
    let state = |wcx: &mut VisualTestContext| {
        wcx.update(|_, cx| {
            let a = view.read(cx);
            (a.screen, a.tour.as_ref().map(|t| t.at), a.ring.map(|r| r.id))
        })
    };
    assert_eq!(state(wcx), (Screen::Notes, Some(0), Some("nav-notes")));
    assert!(ring_drawn() && exists(wcx, "tour-card"));
    // the scrim takes the click: Settings stays shut
    click(wcx, "nav-settings");
    assert_eq!(state(wcx).0, Screen::Notes);
    keys(wcx, "enter");
    assert_eq!(state(wcx).1, Some(1));
    keys(wcx, "left");
    assert_eq!(state(wcx).1, Some(0));
    let steps = tours::steps_for(app_menu::shown()).len();
    for _ in 1..steps {
        click(wcx, "tour-next");
    }
    assert_eq!(state(wcx).1, Some(steps - 1));
    click(wcx, "tour-next");
    assert_eq!(state(wcx), (keys_page, None, None), "Done");
    dispatch(wcx, TakeTour);
    click(wcx, "tour-skip");
    assert_eq!(state(wcx), (keys_page, None, None), "Skip tour");
    dispatch(wcx, TakeTour);
    dispatch(wcx, Back);
    assert_eq!(state(wcx), (keys_page, None, None), "Esc");
    assert!(!Prefs::path(d.path()).exists(), "a tour saves nothing");
}

/// F10 opens the ☰ menu with every `MENU_BAR` command, Esc closes it; on a Mac there is none.
#[gpui_kit::test]
fn app_menu_lists_the_menu_bar(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (view, wcx) = past_welcome(cx, d.path());
    if !app_menu::shown() {
        assert!(!exists(wcx, app_menu::BUTTON));
        return;
    }
    assert!(exists(wcx, app_menu::BUTTON));
    dispatch(wcx, AppMenu);
    assert!(wcx.update(|_, cx| view.read(cx).app_menu.is_some()));
    let rows: Vec<&str> = gpui_stack_app::qa::noted_menu()
        .iter()
        .filter_map(|c| c.action)
        .collect();
    let want: Vec<&str> = MENU_BAR
        .iter()
        .flat_map(|(_, ids)| ids.iter().copied().filter(|id| *id != "-"))
        .collect();
    assert_eq!(rows, want);
    dispatch(wcx, Back);
    assert!(wcx.update(|_, cx| view.read(cx).app_menu.is_none()));
    // the button opens it, and a press on it again closes it
    click(wcx, app_menu::BUTTON);
    assert!(wcx.update(|_, cx| view.read(cx).app_menu.is_some()));
    click(wcx, app_menu::BUTTON);
    assert!(wcx.update(|_, cx| view.read(cx).app_menu.is_none()));
}
