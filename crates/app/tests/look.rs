use gpui_kit::component::{ThemeMode, ThemeSet};
use gpui_stack_app::look::{self, Accent, Look, THEME_FILE, Zoom, accent, contrast};

#[test]
fn theme_json_parses() {
    let set: ThemeSet = serde_json::from_str(THEME_FILE).unwrap();
    for name in [look::LIGHT, look::DARK] {
        assert!(set.themes.iter().any(|t| t.name == name), "{name} missing");
    }
}

/// Text on every accent's fill holds 4.5:1 in both modes.
#[test]
fn accent_contrast() {
    for a in Accent::ALL {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let (fill, on) = accent(a, mode);
            let r = contrast(fill.to_rgb(), on.to_rgb());
            assert!(r >= 4.5, "{a:?} in {mode:?}: {r}");
        }
    }
}

#[test]
fn zoom_steps_and_holds_its_range() {
    assert_eq!(Zoom::default().zoomed_in().get(), 110);
    assert_eq!(Zoom::percent(500).get(), Zoom::MAX);
    assert_eq!(Zoom::percent(10).get(), Zoom::MIN);
    let saved: Look = serde_json::from_str(r#"{"zoom": "big"}"#).unwrap();
    assert_eq!(saved.zoom, Zoom::default(), "a bad zoom is the default, never an error");
    let z = Look {
        zoom: Zoom::percent(150),
        ..Look::default()
    };
    assert!((f32::from(z.rem()) - 21.).abs() < 0.01);
}

#[test]
fn contrast_pairs_resolve() {
    assert!(contrast::pairs().count() > 10);
}
