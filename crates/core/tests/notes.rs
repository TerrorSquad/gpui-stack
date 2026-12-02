use gpui_stack_core::notes::{Note, Notes};

fn store() -> Notes {
    let mut n = Notes::default();
    for (title, body, updated) in [
        ("Groceries", "milk, eggs", 1),
        ("Ideas", "a notes app in GPUI", 3),
        ("Trip", "pack eggs", 2),
    ] {
        let id = n.take_id();
        n.notes.push(Note {
            id,
            title: title.into(),
            body: body.into(),
            updated,
        });
    }
    n
}

#[test]
fn search_matches_every_word_newest_first() {
    let n = store();
    let titles = |q: &str| n.search(q).iter().map(|x| x.title.clone()).collect::<Vec<_>>();
    assert_eq!(titles(""), ["Ideas", "Trip", "Groceries"]);
    assert_eq!(titles("EGGS"), ["Trip", "Groceries"]);
    assert_eq!(titles("eggs pack"), ["Trip"]);
    assert!(titles("nothing").is_empty());
}

#[test]
fn ids_are_never_reused() {
    let mut n = store();
    n.notes.clear();
    assert_eq!(n.take_id(), 3);
}

#[test]
fn notes_round_trip_through_disk() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(Notes::load(d.path()).unwrap(), Notes::default());
    let n = store();
    n.save(d.path()).unwrap();
    assert_eq!(Notes::load(d.path()).unwrap(), n);
}

#[test]
fn a_damaged_file_is_an_error_never_a_default() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(Notes::path(d.path()), "{ not json").unwrap();
    assert!(Notes::load(d.path()).is_err());
}
