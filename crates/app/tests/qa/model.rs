//! The model test: random operations on the window and on a tiny model of it (the notes' ids and the undo
//! stacks), compared after every step. A skeleton to grow with the app: add a field to the model and an operation
//! for each new behaviour.

use crate::common::{dispatch, frames, start};
use gpui_kit::TestAppContext;
use gpui_stack_app::actions::{DeleteNote, NewNote, Redo, Undo};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore as _, SeedableRng as _};

/// A number below `n` from the seeded stream (the bias of `%` doesn't matter for a walk).
fn below(rng: &mut ChaCha8Rng, n: usize) -> usize {
    usize::try_from(rng.next_u64() % n as u64).unwrap_or(0)
}

#[derive(Default, Debug)]
struct Model {
    count: usize,
    /// Each undo step: how the count changes when it is undone.
    done: Vec<isize>,
    undone: Vec<isize>,
}

impl Model {
    fn change(&mut self, delta: isize) {
        self.count = self.count.saturating_add_signed(delta);
        if self.done.len() == gpui_stack_app::undo::DEPTH {
            self.done.remove(0);
        }
        self.done.push(-delta);
        self.undone.clear();
    }
}

#[gpui_kit::test]
fn window_follows_the_model(cx: &mut TestAppContext) {
    for seed in 0..4 {
        let d = tempfile::tempdir().unwrap();
        let (view, wcx) = start(cx, d.path());
        let mut model = Model::default();
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        for step in 0..150 {
            let op = below(&mut rng, 4);
            match op {
                0 => {
                    dispatch(wcx, NewNote);
                    model.change(1);
                }
                1 => {
                    let open = wcx.update(|_, cx| view.read(cx).selected.is_some());
                    dispatch(wcx, DeleteNote);
                    if open {
                        model.change(-1);
                    }
                }
                2 => {
                    dispatch(wcx, Undo);
                    if let Some(d) = model.done.pop() {
                        model.count = model.count.saturating_add_signed(d);
                        model.undone.push(-d);
                    }
                }
                _ => {
                    dispatch(wcx, Redo);
                    if let Some(d) = model.undone.pop() {
                        model.count = model.count.saturating_add_signed(d);
                        model.done.push(-d);
                    }
                }
            }
            frames(wcx);
            let (count, depth) = wcx.update(|_, cx| (view.read(cx).notes.notes.len(), view.read(cx).undo.depth()));
            assert_eq!(count, model.count, "seed {seed} step {step} op {op}: {model:?}");
            assert_eq!(depth, (model.done.len(), model.undone.len()), "seed {seed} step {step}");
        }
    }
}
