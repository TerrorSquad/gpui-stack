use gpui_stack_core::fsio::{Fault, Faults, Op};
use gpui_stack_core::store::{read_json, write_json};

#[test]
fn a_full_disk_leaves_the_old_file_whole_and_no_temp() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("x.json");
    write_json(&path, &vec![1, 2, 3]).unwrap();
    let faults = Faults::under(d.path());
    faults.add(&[Op::Write], 0, None, Fault::Full);
    assert!(write_json(&path, &vec![4]).is_err());
    drop(faults);
    assert_eq!(read_json::<Vec<i32>>(&path).unwrap(), Some(vec![1, 2, 3]));
    let names: Vec<_> = std::fs::read_dir(d.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, ["x.json"], "no temp file left");
}

#[test]
fn a_failed_rename_keeps_the_old_file() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("x.json");
    write_json(&path, &"old").unwrap();
    let faults = Faults::under(d.path());
    faults.add(&[Op::Rename], 0, Some(1), Fault::Io);
    assert!(write_json(&path, &"new").is_err());
    assert_eq!(faults.hits(), [1]);
    assert_eq!(read_json::<String>(&path).unwrap().as_deref(), Some("old"));
}
