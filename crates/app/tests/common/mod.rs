//! Shared helpers: an app in a test window over a data folder of its own, frames, clicks and keys.

// not `use gpui_kit::*`: its `test` macro would shadow `#[test]` and recurse
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use gpui_stack_app::app::{Env, GpuiStackApp};
use std::path::Path;
use std::sync::Arc;

/// An environment with only the data folder set.
pub fn env(data: &Path) -> Env {
    let data = data.to_string_lossy().to_string();
    Arc::new(move |k: &str| (k == "GPUI_STACK_DATA_DIR").then(|| data.clone()))
}

/// The app in a test window, its keys bound as `main` binds them.
pub fn start<'a>(cx: &'a mut TestAppContext, data: &Path) -> (Entity<GpuiStackApp>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        gpui_stack_app::app::bind_keys(cx);
    });
    let env = env(data);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let app = GpuiStackApp::new(&env, window, cx);
        gpui_kit::Focusable::focus_handle(&app, cx).focus(window, cx);
        app
    });
    frames(cx);
    (view, cx)
}

/// A few frames with the background work run between them.
pub fn frames(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.run_until_parked();
        cx.update(gpui_kit::test::TestWindowExt::render_frame);
    }
    cx.run_until_parked();
}

pub fn click(cx: &mut VisualTestContext, id: impl Into<gpui_kit::ElementId>) {
    let id = id.into();
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click(id, cx);
    });
    frames(cx);
}

/// A key with the platform's command modifier: `cmd` on macOS, `ctrl` elsewhere (the table's `secondary`).
pub fn sec(key: &str) -> String {
    let m = if cfg!(target_os = "macos") { "cmd" } else { "ctrl" };
    format!("{m}-{key}")
}

pub fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    frames(cx);
}

pub fn dispatch(cx: &mut VisualTestContext, action: impl gpui_kit::Action) {
    cx.update(|window, cx| window.dispatch_action(Box::new(action), cx));
    frames(cx);
}

/// The note titles the list shows.
pub fn titles(view: &Entity<GpuiStackApp>, cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| view.read(cx).listed(cx).into_iter().map(|n| n.title).collect())
}
