use gpui_stack_core::update::{ENABLED, EVERY_MS, due, newer};

fn answer(tag: &str, url: &str) -> Vec<u8> {
    format!(r#"{{"tag_name":"{tag}","html_url":"{url}","draft":false,"prerelease":false}}"#).into_bytes()
}

#[test]
fn a_newer_release_is_found_and_its_page_kept_only_on_our_releases() {
    let ours = "https://github.com/TerrorSquad/gpui-stack/releases/tag/v0.2.0";
    let n = newer(&answer("v0.2.0", ours), "0.1.0").unwrap();
    assert_eq!(n.version.to_string(), "0.2.0");
    assert_eq!(n.page.as_deref(), Some(ours));
    assert_eq!(
        newer(&answer("v0.2.0", "https://evil.example/"), "0.1.0").unwrap().page,
        None
    );
    assert!(newer(&answer("v0.1.0", ours), "0.1.0").is_none());
    assert!(newer(&answer("nonsense", ours), "0.1.0").is_none());
    assert!(newer(b"not json", "0.1.0").is_none());
}

#[test]
fn the_schedule_waits_a_day_and_the_switch_holds_it() {
    assert!(due(true, true, None, 0));
    assert!(!due(true, true, Some(1), EVERY_MS));
    assert!(due(true, true, Some(0), EVERY_MS));
    assert!(!due(true, false, None, 0));
    assert!(!due(false, true, None, 0));
}

/// The template ships with no network request at all.
#[test]
fn update_check_ships_off() {
    assert!(!ENABLED);
}

#[test]
fn updated_only_after_an_upgrade() {
    use gpui_stack_core::update::updated;
    assert!(updated(Some("0.1.0"), "0.2.0"));
    assert!(!updated(None, "0.2.0"), "a first run shows nothing");
    assert!(!updated(Some("0.2.0"), "0.2.0"));
    assert!(!updated(Some("0.3.0"), "0.2.0"), "a downgrade shows nothing");
    assert!(!updated(Some("garbage"), "0.2.0"));
}
