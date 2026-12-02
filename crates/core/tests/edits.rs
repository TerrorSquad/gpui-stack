use gpui_stack_core::edits::{Edit, EditError};
use gpui_stack_core::notes::{Note, Notes};

fn note(id: u64, title: &str) -> Note {
    Note {
        id,
        title: title.into(),
        body: String::new(),
        updated: id,
    }
}

#[test]
fn every_edit_undoes_to_where_it_started() {
    let mut notes = Notes::default();
    let start = notes.clone();
    let undo_add = Edit::Add(note(0, "a")).apply(&mut notes).unwrap();
    let after_add = notes.clone();
    let undo_replace = Edit::Replace(note(0, "b")).apply(&mut notes).unwrap();
    assert_eq!(notes.get(0).unwrap().title, "b");
    let redo = undo_replace.apply(&mut notes).unwrap();
    assert_eq!(notes.notes, after_add.notes);
    redo.apply(&mut notes).unwrap();
    let undo_remove = Edit::Remove(0).apply(&mut notes).unwrap();
    assert!(notes.notes.is_empty());
    undo_remove.apply(&mut notes).unwrap();
    assert_eq!(notes.get(0).unwrap().title, "b");
    Edit::Replace(note(0, "a")).apply(&mut notes).unwrap();
    undo_add.apply(&mut notes).unwrap();
    assert_eq!(notes.notes, start.notes);
}

#[test]
fn a_failing_batch_changes_nothing() {
    let mut notes = Notes::default();
    Edit::Add(note(0, "a")).apply(&mut notes).unwrap();
    let before = notes.clone();
    let batch = Edit::Batch(vec![Edit::Add(note(1, "b")), Edit::Remove(7)]);
    assert_eq!(batch.apply(&mut notes), Err(EditError::Missing));
    assert_eq!(notes.notes, before.notes);
}

#[test]
fn a_batch_undoes_in_reverse() {
    let mut notes = Notes::default();
    let undo = Edit::Batch(vec![Edit::Add(note(0, "a")), Edit::Replace(note(0, "b"))])
        .apply(&mut notes)
        .unwrap();
    undo.apply(&mut notes).unwrap();
    assert!(notes.notes.is_empty());
}

#[test]
fn adding_a_taken_id_is_refused() {
    let mut notes = Notes::default();
    Edit::Add(note(0, "a")).apply(&mut notes).unwrap();
    assert_eq!(Edit::Add(note(0, "b")).apply(&mut notes), Err(EditError::Taken));
}
