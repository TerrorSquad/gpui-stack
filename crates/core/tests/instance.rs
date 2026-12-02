use gpui_stack_core::instance::{HandOff, InstanceError, hand_off, listen, parse_message, runtime_dir};
use std::time::Duration;

#[test]
fn messages_parse() {
    assert_eq!(parse_message(b"gpui-stack 1\n"), Some(vec![]));
    assert_eq!(
        parse_message(b"gpui-stack 1\na\n\nb\n"),
        Some(vec!["a".into(), String::new(), "b".into()])
    );
    assert_eq!(parse_message(b"gpui-stack 2\na\n"), None);
    assert_eq!(parse_message(b"gpui-stack 1\n\xff\n"), None);
}

#[test]
fn a_later_launch_hands_its_arguments_to_the_running_one() {
    let d = tempfile::tempdir().unwrap();
    let rt = d.path().join("rt");
    let rt_s = rt.to_str().unwrap().to_string();
    let dir = runtime_dir(&|k: &str| (k == "GPUI_STACK_RUNTIME_DIR").then(|| rt_s.clone())).unwrap();
    assert_eq!(hand_off(&dir, &["x".into()]), HandOff::NotRunning);
    let (tx, rx) = async_channel::unbounded();
    let listener = listen(&dir, tx.clone()).unwrap();
    assert!(matches!(listen(&dir, tx), Err(InstanceError::Running)));
    assert_eq!(hand_off(&dir, &["gpui-stack://open?note=1".into()]), HandOff::Delivered);
    let got = rx.recv_blocking().unwrap();
    assert_eq!(got, ["gpui-stack://open?note=1"]);
    drop(listener);
    std::thread::sleep(Duration::from_millis(100));
    assert!(
        !dir.join("gpui-stack.sock").exists(),
        "the socket goes with the listener"
    );
}
