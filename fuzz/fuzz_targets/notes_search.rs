//! Any query over any notes: never panics, and every hit has every word.
#![no_main]

use gpui_stack_core::notes::{Note, Notes};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: (&str, Vec<(String, String)>)| {
    let (query, rows) = input;
    let notes = Notes {
        notes: rows
            .into_iter()
            .enumerate()
            .map(|(i, (title, body))| Note { id: i as u64, title, body, updated: i as u64 })
            .collect(),
        next_id: 0,
    };
    for hit in notes.search(query) {
        let text = format!("{} {}", hit.title, hit.body).to_lowercase();
        assert!(query.split_whitespace().all(|w| text.contains(&w.to_lowercase())));
    }
});
