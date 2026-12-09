use gpui_stack_app::install::{
    APP_ID, MARK, SCHEME, desktop_entry, entry_program, exec_arg, info_plist, install_desktop, uninstall_desktop,
};
use std::path::Path;

#[test]
fn the_desktop_entry_opens_the_scheme_and_is_marked() {
    let e = desktop_entry(Path::new("/opt/x/gpui-stack"));
    assert!(e.contains(&format!("MimeType=x-scheme-handler/{SCHEME};")));
    assert!(e.lines().any(|l| l == MARK));
    assert!(e.contains("Exec=/opt/x/gpui-stack %u"));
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

/// From an `AppImage` the entry runs the image itself (`$APPIMAGE`), never the program inside its mount, which goes
/// when it quits. A relative or empty `$APPIMAGE` is ignored.
#[test]
fn an_appimage_entry_runs_the_image() {
    let exe = Path::new("/tmp/.mount_x/usr/bin/gpui-stack");
    let image = |v: &'static str| move |k: &str| (k == "APPIMAGE").then(|| v.to_owned());
    assert_eq!(
        entry_program(&image("/home/me/Apps/GPUI-Stack-x86_64.AppImage"), exe),
        Path::new("/home/me/Apps/GPUI-Stack-x86_64.AppImage")
    );
    assert_eq!(entry_program(&image("relative.AppImage"), exe), exe);
    assert_eq!(entry_program(&|_: &str| None, exe), exe);
}

/// `--version` answers `<slug> <version>` and opens no window (the `AppImage` smoke and packagers read it).
#[test]
fn version_flag_prints_the_version() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_gpui-stack"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("gpui-stack {}\n", env!("CARGO_PKG_VERSION"))
    );
}

/// A plain path goes in bare (Ubuntu 22.04's xdg-open fallback fails on a quoted program); anything else is quoted
/// and escaped by the Desktop Entry spec.
#[test]
fn exec_quotes_only_when_needed() {
    assert_eq!(
        exec_arg("/home/me/Apps/App-x86_64.AppImage"),
        "/home/me/Apps/App-x86_64.AppImage"
    );
    assert_eq!(exec_arg("/Apps/My App"), "\"/Apps/My App\"");
    assert_eq!(exec_arg("/a$b\"c%d"), r#""/a\\$b\\"c%%d""#);
    assert_eq!(exec_arg(""), "\"\"");
}
