/// `test-support` (the control registry, the core's disk faults) is turned on only by dev-dependencies: a shipped
/// window never has it.
#[test]
fn test_support_test_only() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let shipped = manifest.split("[dev-dependencies]").next().unwrap();
    let deps = shipped.split("[dependencies]").nth(1).unwrap();
    assert!(
        !deps.contains("test-support"),
        "a [dependencies] row turns test-support on"
    );
    assert!(!deps.contains("test-hooks"), "a [dependencies] row turns test-hooks on");
    let dist = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../dist-workspace.toml")).unwrap();
    assert!(!dist.contains("test-support"), "dist builds with test-support");
}
