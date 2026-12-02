use gpui_stack_core::paths::data_dir;
use std::path::PathBuf;

#[test]
fn the_variable_wins_then_the_platform_folder() {
    let env = |k: &str| match k {
        "GPUI_STACK_DATA_DIR" => Some("/data".to_string()),
        "HOME" => Some("/home/me".to_string()),
        _ => None,
    };
    assert_eq!(data_dir(&env), Some(PathBuf::from("/data")));
    let env = |k: &str| (k == "HOME").then(|| "/home/me".to_string());
    let want = if cfg!(target_os = "macos") {
        "/home/me/Library/Application Support/gpui-stack"
    } else {
        "/home/me/.local/share/gpui-stack"
    };
    assert_eq!(data_dir(&env), Some(PathBuf::from(want)));
    assert_eq!(data_dir(&|_: &str| None), None);
}
