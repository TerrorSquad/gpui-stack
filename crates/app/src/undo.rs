//! The session's undo and redo: two stacks of inverse edits, memory only. An undo is an ordinary edit applied
//! through `apply_edit`, never a file copy.

use gpui_stack_core::edits::Edit;

/// How many steps are kept; the oldest go first.
pub const DEPTH: usize = 100;

#[derive(Default, Debug)]
pub struct Undo {
    done: Vec<(String, Edit)>,
    undone: Vec<(String, Edit)>,
}

impl Undo {
    /// A new change: its inverse is kept, and what was undone can't be redone any more.
    pub fn record(&mut self, label: String, inverse: Edit) {
        self.undone.clear();
        self.push_done(label, inverse);
    }

    fn push_done(&mut self, label: String, inverse: Edit) {
        if self.done.len() == DEPTH {
            self.done.remove(0);
        }
        self.done.push((label, inverse));
    }

    /// The step to undo now.
    pub fn take_undo(&mut self) -> Option<(String, Edit)> {
        self.done.pop()
    }

    pub fn take_redo(&mut self) -> Option<(String, Edit)> {
        self.undone.pop()
    }

    /// An undo ran: its own inverse is what redo applies.
    pub fn undid(&mut self, label: String, inverse: Edit) {
        self.undone.push((label, inverse));
    }

    /// A redo ran: undo can take it back again.
    pub fn redid(&mut self, label: String, inverse: Edit) {
        self.push_done(label, inverse);
    }

    #[must_use]
    pub fn depth(&self) -> (usize, usize) {
        (self.done.len(), self.undone.len())
    }

    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }
}
