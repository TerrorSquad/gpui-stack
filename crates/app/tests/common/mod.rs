//! Shared helpers: an app in a test window over a data folder of its own, frames, clicks and keys.

// not `use gpui_kit::*`: its `test` macro would shadow `#[test]` and recurse
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, Entity, TestAppContext, VisualTestContext};
use gpui_stack_app::app::{Env, GpuiStackApp};
use std::path::Path;
use std::sync::Arc;

/// An environment with only the data folder set.
pub fn env(data: &Path) -> Env {
    let data = data.to_string_lossy().to_string();
    Arc::new(move |k: &str| (k == "GPUI_STACK_DATA_DIR").then(|| data.clone()))
}

struct Bound;

impl gpui_kit::Global for Bound {}

/// The app in a test window, its keys bound as `main` binds them.
pub fn start<'a>(cx: &'a mut TestAppContext, data: &Path) -> (Entity<GpuiStackApp>, &'a mut VisualTestContext) {
    // once per test: each call adds every binding again, and a keymap grown by every window a test opens makes each
    // key lookup (tooltips, the palette, Settings' Keys) slower, so a test opening a window per control grew quadratic
    cx.update(|cx| {
        if !cx.has_global::<Bound>() {
            gpui_kit::init(cx);
            gpui_stack_app::app::bind_keys(cx);
            cx.set_global(Bound);
        }
    });
    let env = env(data);
    // inside gpui-kit's Root, as `main` opens it (Root moves focus on Tab and hosts overlays)
    let built = std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot = built.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let app = cx.new(|cx| GpuiStackApp::new(&env, window, cx));
        let focus = gpui_kit::Focusable::focus_handle(app.read(cx), cx);
        focus.focus(window, cx);
        *slot.borrow_mut() = Some(app.clone());
        gpui_kit::base::Root::new(app, window, cx)
    });
    let view = built.borrow_mut().take().unwrap();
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

/// Whether `id` was drawn in the last frame where a click can reach it.
pub fn clickable(cx: &mut VisualTestContext, id: &gpui_kit::ElementId) -> bool {
    cx.update(|window, _| window.try_find(id.clone()).is_some_and(|e| e.visible()))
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
