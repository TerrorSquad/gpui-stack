/// The faults exist only with `test-hooks`, which only dev-dependencies turn on: a shipped build has none.
#[test]
fn fsio_faults_test_only() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let deps = manifest.split("[dev-dependencies]").next().unwrap();
    assert!(
        !deps.contains("features = [\"test-hooks\"]"),
        "test-hooks only in dev-dependencies"
    );
    let workspace = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../app/Cargo.toml")).unwrap();
    let app_deps = workspace.split("[dev-dependencies]").next().unwrap();
    assert!(
        !app_deps.contains("test-hooks\"]") || app_deps.contains("test-support = ["),
        "the app turns test-hooks on only through its test-only test-support"
    );
}

/// Every write in the core goes through `fsio`: no `std::fs` writer elsewhere.
#[test]
fn fsio_is_the_only_writer() {
    let src = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
    let writers = [
        "fs::write(",
        "File::create(",
        "fs::rename(",
        "fs::create_dir_all(",
        "fs::copy(",
    ];
    for entry in std::fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        // fsio is the writer; instance makes its runtime folder and socket, which aren't app data
        if path.extension().is_none_or(|e| e != "rs") || name == "fsio.rs" || name == "instance.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for w in writers {
            assert!(!text.contains(w), "{name} calls {w} directly: go through fsio");
        }
    }
}
