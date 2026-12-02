use gpui_stack_app::undo::{DEPTH, Undo};
use gpui_stack_core::edits::Edit;

#[test]
fn a_new_change_drops_the_redo_and_depth_is_capped() {
    let mut u = Undo::default();
    for i in 0..DEPTH + 5 {
        u.record(format!("{i}"), Edit::Remove(i as u64));
    }
    assert_eq!(u.depth(), (DEPTH, 0));
    let (label, e) = u.take_undo().unwrap();
    u.undid(label, e);
    assert!(u.can_redo());
    u.record("new".into(), Edit::Remove(0));
    assert!(!u.can_redo());
}
