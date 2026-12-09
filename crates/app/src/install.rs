//! `--install-desktop` (Linux: the app menu entry, the icon and the URL scheme), `--uninstall-desktop`, and
//! `--install-app` (macOS: an `.app` bundle in `~/Applications`, opening the URL scheme). Only under the user's home
//! (or `--to`), never a system folder or `sudo`; idempotent; uninstall removes only what install wrote (the desktop
//! file only with our mark). Helpers (`update-desktop-database`, `xdg-mime`, `codesign`) are best effort.

use gpui_stack_core::{APP_NAME, APP_SLUG, fsio, store};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The reverse-DNS id: the desktop file's name and the bundle id. `tools/rename.sh` rewrites it.
pub const APP_ID: &str = "io.github.TerrorSquad.GpuiStack";
/// The URL scheme the app opens (`gpui-stack://…`), handed to the running window (`instance`).
pub const SCHEME: &str = "gpui-stack";
/// The line that marks a desktop file as ours: uninstall removes no other.
pub const MARK: &str = "X-GpuiStack-Installed=true";
const ICON: &[u8] = include_bytes!("../assets/icon.svg");

/// What an install did: the files written and what each helper said.
#[derive(Debug, Default)]
pub struct Done {
    pub written: Vec<PathBuf>,
    pub notes: Vec<String>,
}

type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

fn data_home(env: Env) -> io::Result<PathBuf> {
    if let Some(x) = env("XDG_DATA_HOME").filter(|d| d.starts_with('/')) {
        return Ok(PathBuf::from(x));
    }
    home(env).map(|h| h.join(".local/share"))
}

fn home(env: Env) -> io::Result<PathBuf> {
    env("HOME")
        .filter(|h| h.starts_with('/'))
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("HOME isn't set"))
}

fn write(path: &Path, bytes: &[u8], done: &mut Done) -> io::Result<()> {
    store::write_atomic(path, bytes).map_err(io::Error::other)?;
    done.written.push(path.to_path_buf());
    Ok(())
}

/// One argument by the Desktop Entry spec's rules. A plain path goes in bare: xdg-open's own fallback (no desktop
/// session, as in Ubuntu 22.04's) takes the Exec line's first word as the program, quotes and all, and fails on a
/// quoted one. Anything else is in double quotes with `"`, `` ` ``, `$` and `\` escaped by a backslash, `%` doubled
/// (it starts field codes), and then the string value's own escapes (`\\`, `\n`) on top.
#[must_use]
pub fn exec_arg(arg: &str) -> String {
    if !arg.is_empty()
        && arg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/._+-,:@".contains(&b))
    {
        return arg.to_owned();
    }
    let mut quoted = String::from("\"");
    for c in arg.chars() {
        match c {
            '"' | '`' | '$' | '\\' => {
                quoted.push('\\');
                quoted.push(c);
            }
            '%' => quoted.push_str("%%"),
            _ => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted.replace('\\', "\\\\").replace('\n', "\\n")
}

/// The desktop entry for `exe`.
#[must_use]
pub fn desktop_entry(exe: &Path) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName={APP_NAME}\nExec={} %u\nIcon={APP_ID}\nTerminal=false\n\
         Categories=Utility;\nMimeType=x-scheme-handler/{SCHEME};\nStartupWMClass={APP_SLUG}\n{MARK}\n",
        exec_arg(&exe.to_string_lossy())
    )
}

fn helper(done: &mut Done, program: &str, args: &[&str]) {
    match Command::new(program).args(args).output() {
        Ok(o) if o.status.success() => done.notes.push(format!("ran {program}")),
        Ok(_) => done
            .notes
            .push(format!("{program} didn't succeed (not needed on every desktop)")),
        Err(_) => done
            .notes
            .push(format!("{program} isn't installed (not needed on every desktop)")),
    }
}

/// The program the desktop entry runs: an `AppImage`'s own path (`$APPIMAGE`, set by its runtime: the program inside
/// it lives in a mount that goes when it quits), else `exe`. An `AppImage` moved later needs `--install-desktop` again.
#[must_use]
pub fn entry_program(env: Env, exe: &Path) -> PathBuf {
    env("APPIMAGE")
        .filter(|p| p.starts_with('/'))
        .map_or_else(|| exe.to_path_buf(), PathBuf::from)
}

pub fn install_desktop(env: Env, exe: &Path) -> io::Result<Done> {
    let share = data_home(env)?;
    let mut done = Done::default();
    let desktop = share.join("applications").join(format!("{APP_ID}.desktop"));
    write(&desktop, desktop_entry(&entry_program(env, exe)).as_bytes(), &mut done)?;
    let icon = share.join("icons/hicolor/scalable/apps").join(format!("{APP_ID}.svg"));
    write(&icon, ICON, &mut done)?;
    let apps = share.join("applications");
    helper(&mut done, "update-desktop-database", &[&apps.to_string_lossy()]);
    helper(
        &mut done,
        "xdg-mime",
        &[
            "default",
            &format!("{APP_ID}.desktop"),
            &format!("x-scheme-handler/{SCHEME}"),
        ],
    );
    Ok(done)
}

pub fn uninstall_desktop(env: Env) -> io::Result<Done> {
    let share = data_home(env)?;
    let mut done = Done::default();
    let desktop = share.join("applications").join(format!("{APP_ID}.desktop"));
    // one without our mark is someone else's: never removed
    if std::fs::read_to_string(&desktop).is_ok_and(|t| t.lines().any(|l| l == MARK)) {
        std::fs::remove_file(&desktop)?;
        done.written.push(desktop);
    }
    let icon = share.join("icons/hicolor/scalable/apps").join(format!("{APP_ID}.svg"));
    if icon.exists() {
        std::fs::remove_file(&icon)?;
        done.written.push(icon);
    }
    Ok(done)
}

/// The bundle's Info.plist.
#[must_use]
pub fn info_plist(version: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>{APP_NAME}</string>
  <key>CFBundleIdentifier</key><string>{APP_ID}</string>
  <key>CFBundleExecutable</key><string>{APP_SLUG}</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>{version}</string>
  <key>CFBundleVersion</key><string>{version}</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>CFBundleURLTypes</key>
  <array><dict>
    <key>CFBundleURLName</key><string>{APP_ID}</string>
    <key>CFBundleURLSchemes</key><array><string>{SCHEME}</string></array>
  </dict></array>
</dict>
</plist>
"#
    )
}

/// Writes `<to or ~/Applications>/<APP_NAME>.app` around a copy of `exe`, ad-hoc signed.
pub fn install_app(env: Env, exe: &Path, to: Option<&Path>) -> io::Result<Done> {
    let dir = match to {
        Some(d) => d.to_path_buf(),
        None => home(env)?.join("Applications"),
    };
    let app = dir.join(format!("{APP_NAME}.app"));
    let mut done = Done::default();
    write(
        &app.join("Contents/Info.plist"),
        info_plist(env!("CARGO_PKG_VERSION")).as_bytes(),
        &mut done,
    )?;
    let bin = app.join("Contents/MacOS").join(APP_SLUG);
    fsio::create_dir_all(bin.parent().unwrap_or(&app))?;
    fsio::copy(exe, &bin)?;
    done.written.push(bin);
    helper(
        &mut done,
        "codesign",
        &["--force", "--sign", "-", &app.to_string_lossy()],
    );
    Ok(done)
}
