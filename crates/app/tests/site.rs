//! The website's pages the window opens (`site.rs`, ADR 0007): one address prefix, every guide page the window
//! names exists, every label the guide bolds is drawn, and the "Updated to" card after an update.

use crate::common::{click, dispatch, frames, start};
use gpui_kit::TestAppContext;
use gpui_stack_app::actions::{ACTIONS, Help};
use gpui_stack_app::prefs::Prefs;
use gpui_stack_app::site::{GUIDE, PREFIX, url};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn app_source() -> String {
    let mut source = String::new();
    for entry in std::fs::read_dir(root().join("crates/app/src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            source.push_str(&std::fs::read_to_string(path).unwrap());
        }
    }
    source
}

#[test]
fn site_prefix_pinned() {
    assert_eq!(PREFIX, "https://terrorsquad.github.io/gpui-stack/");
    let base = std::fs::read_to_string(root().join("tools/site.py")).unwrap();
    assert!(
        base.contains(&format!("BASE = \"{PREFIX}\"")),
        "tools/site.py's BASE is site::PREFIX"
    );
    assert_eq!(url("notes").unwrap(), format!("{PREFIX}guide/notes.html"));
    assert_eq!(url("index").unwrap(), format!("{PREFIX}guide/"));
    assert_eq!(url("whats-new#0.2.0").unwrap(), format!("{PREFIX}whats-new.html#0.2.0"));
    for bad in [
        "",
        "nope",
        "../index",
        "notes.html",
        "https://example.org",
        "notes#a b",
        "notes#x\"y",
    ] {
        assert_eq!(url(bad), None, "{bad}");
    }
}

/// `GUIDE` is exactly the pages in `docs/guide/`, and every page literal the window passes to `site::open` is one.
#[test]
fn guide_links_exist() {
    let files: BTreeSet<String> = std::fs::read_dir(root().join("docs/guide"))
        .unwrap()
        .filter_map(|e| {
            let name = e.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".md").map(String::from)
        })
        .collect();
    let listed: BTreeSet<String> = GUIDE.iter().map(|p| (*p).to_owned()).collect();
    assert_eq!(listed, files, "site::GUIDE and docs/guide/ differ");
    let source = app_source();
    let mut named = 0;
    for call in source.split("site::open(").skip(1) {
        let arg = call.trim_start();
        if let Some(literal) = arg.strip_prefix('"') {
            let page = literal.split('"').next().unwrap();
            assert!(url(page).is_some(), "no guide page {page:?}");
            named += 1;
        } else if arg.starts_with("page, cx)") {
            // chrome's `?` and Learn more: their pages are checked where they are drawn (a debug assertion the
            // crawler reaches) and below
        } else {
            assert!(
                arg.starts_with("&format!(\"whats-new#"),
                "a page built at runtime: {}",
                &arg[..40]
            );
        }
    }
    assert!(named > 0, "the scan found the calls");
    // the pages chrome's `?` and Learn more open: `help_link(name, "page")`, `section_title_help(title, "page")`,
    // `learn_more("page")` and `empty_state(.., "page", cx)` name them as their last literal
    let mut helped = 0;
    for call in ["help_link(", "section_title_help(", "learn_more(", "empty_state("] {
        for rest in source.split(call).skip(1) {
            let args = &rest[..rest.find(')').unwrap_or(rest.len())];
            if args.contains(": ") {
                continue; // the definition
            }
            let page = args.rsplit('"').nth(1).filter(|_| args.matches('"').count() >= 2);
            if let Some(page) = page {
                assert!(url(page).is_some(), "{call}…: no guide page {page:?}");
                helped += 1;
            }
        }
    }
    assert!(helped > 0, "the scan found chrome's guide links");
}

/// Every `**bold**` in the guide is a label the window draws: a registry label or a string the app's source holds
/// whole (each part of "A › B").
#[test]
fn guide_labels_exist() {
    let source = app_source();
    let mut missing = Vec::new();
    for page in GUIDE {
        let text = std::fs::read_to_string(root().join(format!("docs/guide/{page}.md"))).unwrap();
        for bold in text.split("**").skip(1).step_by(2) {
            let label = bold.split_whitespace().collect::<Vec<_>>().join(" ");
            let found = |l: &str| ACTIONS.iter().any(|d| d.label == l) || source.contains(&format!("\"{l}\""));
            if !label.split(" › ").all(found) {
                missing.push(format!("{page}: {label}"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "bold in the guide but not a label on screen:\n{}",
        missing.join("\n")
    );
}

#[gpui_kit::test]
fn help_opens_the_guide(cx: &mut TestAppContext) {
    let d = tempfile::tempdir().unwrap();
    let (_, wcx) = start(cx, d.path());
    dispatch(wcx, Help);
    assert_eq!(wcx.opened_url(), url("index"));
}

/// A first run shows no card and remembers this version; an older one shows it once, and What's new opens this
/// version's notes and records it.
#[gpui_kit::test]
fn updated_card_once_after_an_update(cx: &mut TestAppContext) {
    let running = env!("CARGO_PKG_VERSION");
    let d = tempfile::tempdir().unwrap();
    let (view, wcx) = start(cx, d.path());
    let first = wcx.update(|_, cx| {
        let app = view.read(cx);
        (app.whats_new, app.prefs.last_version.clone())
    });
    assert_eq!(first, (false, Some(running.to_owned())), "a first run");
    assert!(!Prefs::path(d.path()).exists(), "starting writes nothing");

    let d = tempfile::tempdir().unwrap();
    let old = Prefs {
        last_version: Some("0.0.1".into()),
        welcomed: true,
        ..Prefs::default()
    };
    old.save(d.path()).unwrap();
    let (view, wcx) = start(cx, d.path());
    assert!(wcx.update(|_, cx| view.read(cx).whats_new));
    click(wcx, "whats-new-open");
    frames(wcx);
    assert!(!wcx.update(|_, cx| view.read(cx).whats_new));
    assert_eq!(wcx.opened_url(), url(&format!("whats-new#{running}")));
    assert_eq!(Prefs::load(d.path()).unwrap().last_version.as_deref(), Some(running));
}
