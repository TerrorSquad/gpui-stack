use gpui_stack_app::look::ThemePref;
use gpui_stack_app::prefs::Prefs;

#[test]
fn unknown_keys_are_kept() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        Prefs::path(d.path()),
        r#"{"appearance":{"theme":"dark"},"fromLater":{"a":1}}"#,
    )
    .unwrap();
    let mut p = Prefs::load(d.path()).unwrap();
    assert_eq!(p.appearance.theme, ThemePref::Dark);
    p.check_updates = true;
    p.save(d.path()).unwrap();
    let raw: serde_json::Value = serde_json::from_slice(&std::fs::read(Prefs::path(d.path())).unwrap()).unwrap();
    assert_eq!(raw["fromLater"]["a"], 1);
}

#[test]
fn a_damaged_file_is_reported_not_replaced() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(Prefs::path(d.path()), "{").unwrap();
    assert!(Prefs::load(d.path()).is_err());
}
