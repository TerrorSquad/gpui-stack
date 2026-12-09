//! The GPUI Stack window. One runs per user (docs/adr/0005): a later launch hands its arguments to it and exits
//! before GPUI starts.

use gpui_stack_app::app::{self, Env};
use gpui_stack_app::assets::AppAssets;
use gpui_stack_app::install;
use gpui_stack_core::instance::{self, HandOff, InstanceError};
use std::path::Path;
use std::sync::Arc;

const USAGE: &str = "usage: gpui-stack [gpui-stack:// link]...
  --help                     show this
  --version                  print the version
  --install-desktop          Linux: add the app to the app menu, opening gpui-stack:// links
  --uninstall-desktop        Linux: remove what --install-desktop added
  --install-app [--to DIR]   macOS: write the .app to ~/Applications (or DIR), opening gpui-stack:// links";

const HUNG: &str = "the app is already running but didn't answer; close it and try again";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help") {
        println!("{USAGE}");
        return;
    }
    if args.iter().any(|a| a == "--version") {
        println!("{} {}", gpui_stack_core::APP_SLUG, env!("CARGO_PKG_VERSION"));
        return;
    }
    if let Some(code) = install_flags(&args) {
        std::process::exit(code);
    }
    if let Some(flag) = args.iter().find(|a| a.starts_with("--")) {
        eprintln!("gpui-stack: unknown option {flag}\n{USAGE}");
        std::process::exit(2);
    }
    let dir = match instance::runtime_dir(&|k: &str| std::env::var(k).ok()) {
        Ok(dir) => Some(dir),
        Err(e) => {
            eprintln!("gpui-stack: starting without handing over to a running window: {e}");
            None
        }
    };
    if let Some(dir) = &dir {
        match instance::hand_off(dir, &args) {
            HandOff::Delivered => return,
            HandOff::NoAnswer => {
                eprintln!("gpui-stack: {HUNG}");
                std::process::exit(1);
            }
            HandOff::NotRunning => {}
        }
    }
    let (tx, rx) = async_channel::unbounded::<Vec<String>>();
    let listener = dir.and_then(|dir| match instance::listen(&dir, tx.clone()) {
        Ok(l) => Some(l),
        Err(InstanceError::Running) => {
            // another launch started between our hand-off and now: hand over to it, never a second app
            if instance::hand_off(&dir, &args) == HandOff::Delivered {
                std::process::exit(0);
            }
            eprintln!("gpui-stack: {HUNG}");
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("gpui-stack: later launches won't reach this window: {e}");
            None
        }
    });
    if !args.is_empty() {
        let _ = tx.try_send(args);
    }
    // the icons: without them every icon, the checkbox tick among them, is blank
    let application = gpui_kit::application().with_assets(AppAssets);
    application.on_open_urls(move |urls| {
        let _ = tx.try_send(urls);
    });
    application.run(move |cx| {
        gpui_kit::init(cx);
        app::bind_keys(cx);
        cx.set_menus(gpui_stack_app::actions::menus());
        let mut listener = listener;
        cx.on_app_quit(move |_| {
            drop(listener.take());
            async {}
        })
        .detach();
        let env: Env = Arc::new(|k: &str| std::env::var(k).ok());
        let Some((window, view)) = app::open(&env, cx) else {
            eprintln!("gpui-stack: the window didn't open");
            std::process::exit(1);
        };
        app::follow_socket(rx, window, view, cx);
        cx.activate(true);
    });
}

/// The install flags, run without a window. None when the arguments aren't an install.
fn install_flags(args: &[String]) -> Option<i32> {
    let env = |k: &str| std::env::var(k).ok();
    let exe = std::env::current_exe;
    let (verb, result) = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["--install-desktop"] => ("wrote", exe().and_then(|exe| install::install_desktop(&env, &exe))),
        ["--uninstall-desktop"] => ("removed", install::uninstall_desktop(&env)),
        ["--install-app"] => ("wrote", exe().and_then(|exe| install::install_app(&env, &exe, None))),
        ["--install-app", "--to", dir] => (
            "wrote",
            exe().and_then(|exe| install::install_app(&env, &exe, Some(Path::new(dir)))),
        ),
        _ => return None,
    };
    match result {
        Ok(done) => {
            for path in done.written {
                println!("{verb} {}", path.display());
            }
            for note in done.notes {
                println!("{note}");
            }
            Some(0)
        }
        Err(e) => {
            eprintln!("gpui-stack: {e}");
            Some(1)
        }
    }
}
