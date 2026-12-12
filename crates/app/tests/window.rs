//! The window end to end: notes made, typed, searched, undone; zoom; the palette; saving; a damaged file.

use crate::common::{dispatch, frames, keys, sec, start, titles};
use gpui_kit::TestAppContext;
use gpui_stack_app::actions::{NewNote, Palette, Redo, Undo};
use gpui_stack_app::app::Screen;
use gpui_stack_core::notes::Notes;

#[gpui_kit::test]
fn a_new_note_is_typed_undone_and_redone(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (view, cx) = start(cx, d.path());
    keys(cx, &sec("n"));
    cx.simulate_input("Groceries");
    keys(cx, "enter");
    assert_eq!(titles(&view, cx), ["Groceries"]);
    dispatch(cx, Undo);
    assert_eq!(titles(&view, cx), [""], "the title's edit undone, the note still there");
    dispatch(cx, Undo);
    assert!(titles(&view, cx).is_empty());
    dispatch(cx, Redo);
    dispatch(cx, Redo);
    assert_eq!(titles(&view, cx), ["Groceries"]);
    frames(cx);
    let saved = Notes::load(d.path()).unwrap();
    assert_eq!(saved.notes.len(), 1, "saved off the UI thread");
    assert_eq!(saved.notes[0].title, "Groceries");
}

#[gpui_kit::test]
fn search_shows_only_matching_notes(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (view, cx) = start(cx, d.path());
    for title in ["Milk", "Eggs"] {
        dispatch(cx, NewNote);
        cx.simulate_input(title);
        keys(cx, "enter");
    }
    keys(cx, &sec("f"));
    cx.simulate_input("mil");
    frames(cx);
    assert_eq!(titles(&view, cx), ["Milk"]);
}

#[gpui_kit::test]
fn zoom_keys_scale_the_window_and_are_saved(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (view, cx) = start(cx, d.path());
    keys(cx, &sec("="));
    keys(cx, &sec("="));
    assert_eq!(cx.update(|_, cx| view.read(cx).prefs.appearance.zoom.get()), 120);
    keys(cx, &sec("0"));
    assert_eq!(cx.update(|_, cx| view.read(cx).prefs.appearance.zoom.get()), 100);
    assert!(gpui_stack_app::prefs::Prefs::path(d.path()).exists());
}

#[gpui_kit::test]
fn the_palette_runs_what_was_typed(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (view, cx) = start(cx, d.path());
    dispatch(cx, Palette);
    assert!(cx.update(|_, cx| view.read(cx).palette.is_some()));
    cx.simulate_input("settings");
    keys(cx, "enter");
    let (palette, screen) = cx.update(|_, cx| (view.read(cx).palette.is_some(), view.read(cx).screen));
    assert!(!palette);
    assert!(matches!(screen, Screen::Settings(_)));
    keys(cx, "escape");
    assert_eq!(cx.update(|_, cx| view.read(cx).screen), Screen::Notes);
}

#[gpui_kit::test]
fn a_damaged_notes_file_is_said_and_left_alone(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(Notes::path(d.path()), "{ damaged").unwrap();
    let (view, cx) = start(cx, d.path());
    assert!(cx.update(|_, cx| view.read(cx).problem.is_some()));
    assert_eq!(std::fs::read_to_string(Notes::path(d.path())).unwrap(), "{ damaged");
}

#[gpui_kit::test]
fn toolbar_count_whole_or_gone(cx: &mut TestAppContext) {
    use gpui_kit::test::TestWindowExt as _;
    use gpui_stack_app::look::{self, Look, TextSize};
    let d = tempfile::tempdir().unwrap();
    let (_view, cx) = start(cx, d.path());
    for (w, size) in [
        (1600., TextSize::Default),
        (640., TextSize::Default),
        (640., TextSize::Larger),
    ] {
        cx.simulate_resize(gpui_kit::size(gpui_kit::px(w), gpui_kit::px(600.)));
        cx.update(|window, cx| {
            let look = Look {
                text_size: size,
                ..Look::default()
            };
            look::apply(look, window.appearance(), cx);
        });
        frames(cx);
        let (shown, text) = cx.update(|window, cx| {
            window.render_frame(cx);
            (
                window.find("toolbar-meta").bounds(),
                window.find("toolbar-meta-text").bounds(),
            )
        });
        let half = gpui_kit::px(0.5);
        let inside = text.left() >= shown.left() - half
            && text.right() <= shown.right() + half
            && text.top() >= shown.top() - half
            && text.bottom() <= shown.bottom() + half;
        let gone = text.top() >= shown.bottom();
        assert!(inside || gone, "{w} {size:?}: the count cut: {text:?} in {shown:?}");
        if w > 1500. {
            assert!(inside, "room to spare: the count shows");
        }
    }
}

#[gpui_kit::test]
fn reset_appearance_puts_back_defaults_and_undo_brings_them_back(cx: &mut TestAppContext) {
    use gpui_stack_app::app::SettingsPage;
    use gpui_stack_app::look::{Look, ThemePref};
    let d = tempfile::tempdir().unwrap();
    let (view, cx) = start(cx, d.path());
    cx.update(|window, cx| {
        view.update(cx, |app, cx| {
            app.go(Screen::Settings(SettingsPage::Appearance), window, cx);
        });
    });
    frames(cx);
    crate::common::click(cx, "settings-reset");
    assert!(
        view.read_with(cx, |a, _| a.reset.is_none()),
        "nothing to reset at the defaults"
    );
    crate::common::click(cx, "theme-Dark");
    assert_eq!(view.read_with(cx, |a, _| a.prefs.appearance.theme), ThemePref::Dark);
    crate::common::click(cx, "settings-reset");
    assert_eq!(view.read_with(cx, |a, _| a.prefs.appearance.clone()), Look::default());
    dispatch(cx, Undo);
    assert_eq!(
        view.read_with(cx, |a, _| a.prefs.appearance.theme),
        ThemePref::Dark,
        "Undo puts the replaced values back"
    );
}

#[gpui_kit::test]
fn about_lists_third_party_licences(cx: &mut TestAppContext) {
    use gpui_stack_app::actions::OpenAbout;
    let d = tempfile::tempdir().unwrap();
    let (view, cx) = start(cx, d.path());
    dispatch(cx, OpenAbout);
    crate::common::click(cx, "about-third-party");
    assert!(view.read_with(cx, |a, _| a.third_party));
    crate::common::click(cx, "about-third-party");
    assert!(view.read_with(cx, |a, _| !a.third_party), "and hides again");
}
