use gpui_stack_app::install::{APP_ID, MARK, SCHEME, desktop_entry, info_plist, install_desktop, uninstall_desktop};
use std::path::Path;

#[test]
fn the_desktop_entry_opens_the_scheme_and_is_marked() {
    let e = desktop_entry(Path::new("/opt/x/gpui-stack"));
    assert!(e.contains(&format!("MimeType=x-scheme-handler/{SCHEME};")));
    assert!(e.lines().any(|l| l == MARK));
    assert!(e.contains("Exec=\"/opt/x/gpui-stack\" %u"));
    assert!(info_plist("1.2.3").contains(&format!("<string>{SCHEME}</string>")));
}

#[test]
fn install_then_uninstall_leaves_nothing_and_never_takes_a_file_not_ours() {
    let d = tempfile::tempdir().unwrap();
    let share = d.path().join("share");
    let s = share.to_string_lossy().to_string();
    let env = move |k: &str| (k == "XDG_DATA_HOME").then(|| s.clone());
    let done = install_desktop(&env, Path::new("/opt/x/gpui-stack")).unwrap();
    assert_eq!(done.written.len(), 2);
    let again = install_desktop(&env, Path::new("/opt/x/gpui-stack")).unwrap();
    assert_eq!(again.written, done.written, "idempotent");
    uninstall_desktop(&env).unwrap();
    assert!(done.written.iter().all(|p| !p.exists()));
    let desktop = share.join("applications").join(format!("{APP_ID}.desktop"));
    std::fs::write(&desktop, "[Desktop Entry]\nName=Someone else's\n").unwrap();
    uninstall_desktop(&env).unwrap();
    assert!(desktop.exists(), "a file without our mark stays");
}
