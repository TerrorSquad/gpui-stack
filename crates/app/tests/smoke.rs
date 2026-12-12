//! Screenshot smoke: the real renderer draws each screen offscreen, light and dark; the PNGs land in
//! `target/smoke/` and are checked against the approved copies in `tests/screens/<os>/`.
//!
//! GPUI's macOS platform can't start off the main thread, which a test thread never is
//! (<https://github.com/zed-industries/zed/issues/67713>): on a Mac it says so and passes; `mise run screens` runs it
//! in a native Linux container. Without a GPU renderer (no Vulkan driver) it says so too, except on CI.
#![allow(clippy::unwrap_used)]

use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Entity, HeadlessAppContext, TitlebarOptions, WindowBounds, WindowOptions,
    px, size,
};
use gpui_stack_app::app::{Env, GpuiStackApp, Screen, SettingsPage, TITLE};
use gpui_stack_app::look::{self, ThemePref};
use image::RgbaImage;
use std::path::PathBuf;
use std::sync::Arc;

/// A channel this far off counts the pixel as changed; renderers and drivers differ by a step or two in antialiasing.
const PIXEL_TOLERANCE: u8 = 24;
/// More changed pixels than this share fails the shot: a moved button or a new label is far more.
const CHANGED_SHARE: f64 = 0.002;
/// The share of changed pixels past which `GPUI_STACK_SHOTS=update` writes a new approved copy (about 200 pixels of a
/// 1024x700 shot): below the check's `CHANGED_SHARE`, so a change the check lets through still gets approved.
const UPDATE_SHARE: f64 = 0.0003;
/// Frames a screen gets to settle before its shot.
const SETTLE: usize = 8;

fn out_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/smoke");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn baseline_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/screens")
        .join(std::env::consts::OS)
}

struct Shot {
    cx: HeadlessAppContext,
    window: AnyWindowHandle,
    app: Entity<GpuiStackApp>,
}

impl Shot {
    /// None when this machine can't draw offscreen.
    fn start(env: &Env) -> Option<Shot> {
        if cfg!(target_os = "macos") {
            println!("smoke: skipped, GPUI's Mac platform can't start on a test thread (mise run screens runs it)");
            return None;
        }
        if !matches!(gpui_kit::platform::current_headless_renderer(), Ok(Some(_))) {
            println!("smoke: skipped, no GPU renderer (install mesa-vulkan-drivers)");
            assert!(std::env::var("CI").is_err(), "CI must render the smoke screenshots");
            return None;
        }
        let mut cx = HeadlessAppContext::with_platform(
            gpui_kit::platform::current_platform(true).text_system(),
            Arc::new(gpui_stack_app::assets::AppAssets),
            gpui_kit::platform::current_headless_renderer,
        );
        cx.update(|cx| {
            gpui_kit::init(cx);
            gpui_stack_app::app::bind_keys(cx);
        });
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: gpui_kit::point(px(0.), px(0.)),
                size: size(px(1024.), px(700.)),
            })),
            titlebar: Some(TitlebarOptions {
                title: Some(TITLE.into()),
                ..Default::default()
            }),
            focus: false,
            show: false,
            ..Default::default()
        };
        let (window, app) = cx
            .update(|cx| {
                gpui_kit::open_window(options, cx, |window, cx| {
                    cx.new(|cx| GpuiStackApp::new(env, window, cx))
                })
            })
            .unwrap();
        let mut shot = Shot { cx, window, app };
        shot.frames();
        Some(shot)
    }

    /// Draws until the background work has settled: a fixed number of frames with the executor run between them.
    /// A screen that loads images would also wait until a frame starts no new load (see docs/lessons.md on GPUI's
    /// unpadded atlas).
    fn frames(&mut self) {
        for _ in 0..SETTLE {
            self.cx.run_until_parked();
            self.cx
                .update_window(self.window, |_, w, cx| {
                    gpui_kit::test::TestWindowExt::render_frame(w, cx);
                })
                .unwrap();
        }
        self.cx.run_until_parked();
    }

    fn act(&mut self, f: impl FnOnce(&mut GpuiStackApp, &mut gpui_kit::Window, &mut gpui_kit::Context<GpuiStackApp>)) {
        let app = self.app.clone();
        self.cx
            .update_window(self.window, |_, window, cx| app.update(cx, |a, cx| f(a, window, cx)))
            .unwrap();
        self.frames();
    }

    fn save(&mut self, name: &str) -> RgbaImage {
        let img = self.cx.capture_screenshot(self.window).unwrap();
        img.save(out_dir().join(name)).unwrap();
        compare_baseline(name, &img);
        img
    }

    fn theme(&mut self, theme: ThemePref) {
        self.act(|app, _, cx| {
            app.prefs.appearance.theme = theme;
            look::apply(app.prefs.appearance.clone(), app.system, cx);
        });
    }

    /// The screen in light as `<name>.png`, then in dark as `<name>-dark.png`.
    fn twins(&mut self, name: &str) {
        self.theme(ThemePref::Light);
        let light = self.save(&format!("{name}.png"));
        self.theme(ThemePref::Dark);
        let dark = self.save(&format!("{name}-dark.png"));
        for (img, which) in [(light, "light"), (dark, "dark")] {
            let colours: std::collections::HashSet<_> = img.pixels().map(|p| p.0).collect();
            assert!(colours.len() > 2, "{name} ({which}) is blank");
        }
    }
}

/// Fails when `img` differs from its approved copy, leaving `<name>.diff.png` (changed pixels in red) in
/// `target/smoke/`. `GPUI_STACK_SHOTS=update` approves what was drawn. While no approved folder exists for this OS
/// (a fresh template), shots are only saved: `mise run screens -- update` makes the first approved set.
///
/// The approved copies are drawn where `CI` is set (GitHub's runner and `mise run screens`' container). Run natively,
/// a desktop's own GPU and fonts draw other pixels, so there shots are saved but neither compared nor approved.
fn compare_baseline(name: &str, img: &RgbaImage) {
    if std::env::var("CI").is_err() {
        println!("smoke: {name} not compared outside CI's renderer and fonts (mise run screens compares it)");
        return;
    }
    let img = &image::DynamicImage::ImageRgba8(img.clone()).to_rgb8();
    let path = baseline_dir().join(name);
    let update = std::env::var("GPUI_STACK_SHOTS").is_ok_and(|v| v == "update");
    let approve = || {
        std::fs::create_dir_all(baseline_dir()).unwrap();
        img.save(&path).unwrap();
    };
    if !baseline_dir().exists() && !update {
        println!(
            "smoke: no approved screens for {} yet; {name} saved in target/smoke/",
            std::env::consts::OS
        );
        return;
    }
    if !path.exists() {
        assert!(update, "{name} has no approved copy in {}", path.display());
        approve();
        return;
    }
    let want = image::open(&path).unwrap().into_rgb8();
    if want.dimensions() != img.dimensions() {
        assert!(update, "{name} changed size; GPUI_STACK_SHOTS=update approves it");
        approve();
        return;
    }
    let mut diff = image::RgbImage::new(img.width(), img.height());
    let mut changed = 0u32;
    for ((x, y, a), b) in img.enumerate_pixels().zip(want.pixels()) {
        let off = a.0.iter().zip(b.0).any(|(a, b)| a.abs_diff(b) > PIXEL_TOLERANCE);
        changed += u32::from(off);
        let faded = image::Rgb([a[0] / 3, a[1] / 3, a[2] / 3]);
        diff.put_pixel(x, y, if off { image::Rgb([255, 0, 0]) } else { faded });
    }
    let share = f64::from(changed) / f64::from(img.width() * img.height());
    // within the tolerance the approved copy stays as it is: a clock in the text or an antialiasing step never
    // rewrites a file. An update run approves at a lower share than a check fails at, so a small real change (a
    // word, one new button) is written and reviewed, not left stale under the check's tolerance
    if share > UPDATE_SHARE && update {
        approve();
    } else if share > CHANGED_SHARE {
        let diff_path = out_dir().join(name.replace(".png", ".diff.png"));
        diff.save(&diff_path).unwrap();
        panic!(
            "{name} differs from its approved copy in {:.2} % of its pixels: see {}; GPUI_STACK_SHOTS=update approves it",
            share * 100.,
            diff_path.display()
        );
    }
}

#[test]
fn screenshots() {
    let d = tempfile::tempdir().unwrap();
    let notes = gpui_stack_core::notes::Notes {
        notes: vec![
            gpui_stack_core::notes::Note {
                id: 0,
                title: "Groceries".into(),
                body: "Milk, eggs, bread".into(),
                updated: 2,
            },
            gpui_stack_core::notes::Note {
                id: 1,
                title: "Ideas".into(),
                body: "A notes app in GPUI".into(),
                updated: 1,
            },
        ],
        next_id: 2,
    };
    notes.save(d.path()).unwrap();
    // past the first run: the welcome and the hint have their own shots below
    gpui_stack_app::prefs::Prefs {
        welcomed: true,
        hints_seen: vec!["notes".into()],
        ..Default::default()
    }
    .save(d.path())
    .unwrap();
    let data = d.path().to_string_lossy().to_string();
    let env: Env = Arc::new(move |k: &str| (k == "GPUI_STACK_DATA_DIR").then(|| data.clone()));
    let Some(mut shot) = Shot::start(&env) else { return };
    shot.twins("notes");
    for page in SettingsPage::ALL {
        shot.act(|app, window, cx| app.go(Screen::Settings(page), window, cx));
        shot.twins(&format!("settings-{}", page.label().to_lowercase()));
    }
    shot.act(|app, window, cx| {
        app.go(Screen::Notes, window, cx);
        app.open_palette(window, cx);
    });
    shot.twins("palette");
    // the first run: the welcome, then the notes' hint, the tour's first step and the ☰ menu
    shot.act(|app, window, cx| {
        app.go(Screen::Notes, window, cx);
        app.prefs.welcomed = false;
    });
    shot.twins("welcome");
    shot.act(|app, _, _| {
        app.prefs.welcomed = true;
        app.prefs.hints_seen.clear();
    });
    shot.twins("hint");
    shot.act(|app, window, cx| {
        app.prefs.hints_seen = vec!["notes".into()];
        app.start_tour(window, cx);
    });
    shot.twins("tour");
    shot.act(gpui_stack_app::app::GpuiStackApp::end_tour);
    if gpui_stack_app::app_menu::shown() {
        shot.act(gpui_stack_app::app::GpuiStackApp::toggle_app_menu);
        shot.twins("menu");
    }
}
