//! Every change to the notes is an `Edit`. Applying one gives back its inverse, so undo and redo are ordinary
//! edits (never a file copy), and the window's `apply_edit` is the one place changes happen.

use crate::notes::{Note, Notes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// Adds the note (its id taken from the store).
    Add(Note),
    /// Removes the note with this id.
    Remove(u64),
    /// Replaces the note with the same id.
    Replace(Note),
    /// Several edits as one undo step, applied in order.
    Batch(Vec<Edit>),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EditError {
    #[error("that note isn't there any more")]
    Missing,
    #[error("a note with that id is there already")]
    Taken,
}

impl Edit {
    /// What the edit says in a toast and the undo menu.
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            Edit::Add(n) => format!("Added “{}”", short(&n.title)),
            Edit::Remove(_) => "Deleted a note".into(),
            Edit::Replace(n) => format!("Changed “{}”", short(&n.title)),
            Edit::Batch(v) => format!("{} changes", v.len()),
        }
    }

    /// Applies the edit and gives back the edit that undoes it. On an error nothing has changed (a batch rolls back
    /// what it did).
    pub fn apply(self, notes: &mut Notes) -> Result<Edit, EditError> {
        match self {
            Edit::Add(n) => {
                if notes.get(n.id).is_some() {
                    return Err(EditError::Taken);
                }
                let id = n.id;
                notes.next_id = notes.next_id.max(id + 1);
                notes.notes.push(n);
                Ok(Edit::Remove(id))
            }
            Edit::Remove(id) => {
                let at = notes.notes.iter().position(|n| n.id == id).ok_or(EditError::Missing)?;
                Ok(Edit::Add(notes.notes.remove(at)))
            }
            Edit::Replace(n) => {
                let slot = notes
                    .notes
                    .iter_mut()
                    .find(|m| m.id == n.id)
                    .ok_or(EditError::Missing)?;
                Ok(Edit::Replace(std::mem::replace(slot, n)))
            }
            Edit::Batch(edits) => {
                let mut undo = Vec::new();
                for e in edits {
                    match e.apply(notes) {
                        Ok(u) => undo.push(u),
                        Err(err) => {
                            for u in undo.into_iter().rev() {
                                let _ = u.apply(notes);
                            }
                            return Err(err);
                        }
                    }
                }
                undo.reverse();
                Ok(Edit::Batch(undo))
            }
        }
    }
}

fn short(title: &str) -> String {
    let t = if title.trim().is_empty() {
        "Untitled"
    } else {
        title.trim()
    };
    match t.char_indices().nth(40) {
        Some((i, _)) => format!("{}…", &t[..i]),
        None => t.to_string(),
    }
}
