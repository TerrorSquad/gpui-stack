//! Any bytes as a notes file: an error or notes, never a panic; what parses writes back to the same notes.
#![no_main]

use gpui_stack_core::notes::Notes;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Ok(notes) = serde_json::from_slice::<Notes>(bytes) {
        let again: Notes = serde_json::from_slice(&serde_json::to_vec(&notes).unwrap()).unwrap();
        assert_eq!(again, notes);
    }
});
