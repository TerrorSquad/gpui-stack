//! The monkey: seeded random walks of registry actions, keys, typing and clicks on noted controls. After every step
//! the window must draw and hold its invariants. A failing walk is shrunk (steps dropped while it still fails) and
//! printed with its seed; `mise run monkey` runs long walks by hand.
//!
//! A panic ends the test at once with the seed in its message; an invariant failure is shrunk first.

use crate::common::{frames, start};
use gpui_kit::{TestAppContext, VisualTestContext};
use gpui_stack_app::actions::{self, ACTIONS};
use gpui_stack_app::qa::{Kind, noted};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore as _, SeedableRng as _};

/// A number below `n` from the seeded stream (the bias of `%` doesn't matter for a walk).
fn below(rng: &mut ChaCha8Rng, n: usize) -> usize {
    usize::try_from(rng.next_u64() % n as u64).unwrap_or(0)
}

#[derive(Debug, Clone)]
pub enum Step {
    Action(&'static str),
    Key(&'static str),
    Type(&'static str),
    /// The n-th clickable control the frame noted (modulo how many there are).
    Click(usize),
}

const KEYS: &[&str] = &["escape", "tab", "enter", "backspace", "down", "up"];
const WORDS: &[&str] = &["milk", "Note", "  ", "ünïcode", "x"];
/// Never run by the monkey: each says why.
const NEVER: &[&str] = &["app.quit"];

fn walk(seed: u64, len: usize) -> Vec<Step> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let runnable: Vec<&'static str> = ACTIONS.iter().map(|d| d.id).filter(|id| !NEVER.contains(id)).collect();
    (0..len)
        .map(|_| match below(&mut rng, 4) {
            0 => Step::Action(runnable[below(&mut rng, runnable.len())]),
            1 => Step::Key(KEYS[below(&mut rng, KEYS.len())]),
            2 => Step::Type(WORDS[below(&mut rng, WORDS.len())]),
            _ => Step::Click(below(&mut rng, 64)),
        })
        .collect()
}

fn run_step(cx: &mut VisualTestContext, step: &Step) {
    match step {
        Step::Action(id) => {
            cx.update(|window, cx| actions::run(id, window, cx));
        }
        Step::Key(k) => cx.simulate_keystrokes(k),
        Step::Type(t) => cx.simulate_input(t),
        Step::Click(n) => {
            let clickable: Vec<_> = noted()
                .into_iter()
                .filter(|c| matches!(c.kind, Kind::Button | Kind::Toggle | Kind::Row | Kind::Navigates))
                .collect();
            if let Some(c) = clickable.get(n % clickable.len().max(1)) {
                let id = c.id.clone();
                if crate::common::clickable(cx, &id) {
                    cx.update(|window, cx| {
                        use gpui_kit::test::TestWindowExt as _;
                        window.click(id, cx);
                    });
                }
            }
        }
    }
    frames(cx);
}

/// Runs `steps` in a fresh window; the first broken invariant, if any.
fn replay(cx: &mut TestAppContext, steps: &[Step]) -> Option<String> {
    let d = tempfile::tempdir().unwrap();
    let (view, wcx) = start(cx, d.path());
    for (i, step) in steps.iter().enumerate() {
        run_step(wcx, step);
        let broken = wcx.update(|_, cx| {
            let app = view.read(cx);
            if app.selected.is_some_and(|id| app.notes.get(id).is_none()) {
                return Some("the open note isn't in the notes");
            }
            let mut ids: Vec<u64> = app.notes.notes.iter().map(|n| n.id).collect();
            ids.sort_unstable();
            ids.dedup();
            (ids.len() != app.notes.notes.len()).then_some("two notes share an id")
        });
        if let Some(b) = broken {
            close(wcx);
            return Some(format!("step {i} ({step:?}): {b}"));
        }
    }
    close(wcx);
    None
}

/// Closes a walk's window: the tour's and Show me's placement is app-wide (the app has one window), so two windows
/// each in a tour would re-place each other's card every frame and never settle.
fn close(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.remove_window());
    cx.run_until_parked();
}

/// Drops steps while the walk still fails: the shortest walk that shows the bug.
fn shrink(cx: &mut TestAppContext, mut steps: Vec<Step>) -> Vec<Step> {
    let mut i = 0;
    while i < steps.len() {
        let mut fewer = steps.clone();
        fewer.remove(i);
        if replay(cx, &fewer).is_some() {
            steps = fewer;
        } else {
            i += 1;
        }
    }
    steps
}

fn monkey(cx: &mut TestAppContext, seeds: std::ops::Range<u64>, len: usize) {
    for seed in seeds {
        let steps = walk(seed, len);
        if let Some(why) = replay(cx, &steps) {
            let small = shrink(cx, steps);
            panic!("monkey seed {seed}: {why}\nshrunk to {} steps: {small:#?}", small.len());
        }
    }
}

#[gpui_kit::test]
fn monkey_ci_seeds(cx: &mut TestAppContext) {
    monkey(cx, 0..4, 120);
}

/// Long walks by hand: `MONKEY_WALKS` walks of `MONKEY_STEPS` steps (`mise run monkey`).
#[gpui_kit::test]
#[ignore = "long walks: mise run monkey"]
fn monkey_long(cx: &mut TestAppContext) {
    let n = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let steps = usize::try_from(n("MONKEY_STEPS", 2000)).unwrap_or(2000);
    monkey(cx, 100..100 + n("MONKEY_WALKS", 50), steps);
}

/// How much a soak may end above its warmed-up start: memory, open files and threads that keep growing are a leak.
const SOAK_RSS_MB: u64 = 128;
const SOAK_FDS: u64 = 8;
const SOAK_THREADS: u64 = 10;

/// `VmRSS` (MB) and `Threads` from `/proc/self/status`, and the open file descriptors: None off Linux.
fn held() -> Option<[u64; 3]> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let field = |name: &str| -> Option<u64> {
        let line = status.lines().find(|l| l.starts_with(name))?;
        line.split_whitespace().nth(1)?.parse().ok()
    };
    let fds = u64::try_from(std::fs::read_dir("/proc/self/fd").ok()?.count()).ok()?;
    Some([field("VmRSS:")? / 1024, fds, field("Threads:")?])
}

/// A soak (`mise run soak`): one seeded walk for `SOAK_MINUTES` (default 30), sampling what the process holds every
/// `SOAK_EVERY` steps (default 500); it fails when the last tenth of the samples ends above the warmed-up start (the
/// first tenth's last) by more than the `SOAK_*` bounds. Linux only (/proc).
#[gpui_kit::test]
#[ignore = "a soak: mise run soak"]
fn monkey_soak(cx: &mut TestAppContext) {
    let n = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    if held().is_none() {
        println!("soak: can't measure here (no /proc/self/status: Linux only); skipped");
        return;
    }
    let seed = n("SOAK_SEED", 1);
    let every = usize::try_from(n("SOAK_EVERY", 500)).unwrap_or(500).max(1);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60 * n("SOAK_MINUTES", 30));
    let d = tempfile::tempdir().unwrap();
    let (view, wcx) = start(cx, d.path());
    let mut samples: Vec<[u64; 3]> = Vec::new();
    let mut round = 0;
    while std::time::Instant::now() < until {
        // a fresh stretch of the same seeded stream each round, so a long soak never repeats one short walk
        for step in walk(seed * 1_000_003 + round, every) {
            run_step(wcx, &step);
        }
        round += 1;
        let sample = held().unwrap();
        println!(
            "soak: {} steps: {} MB, {} fds, {} threads",
            round * every as u64,
            sample[0],
            sample[1],
            sample[2]
        );
        samples.push(sample);
        assert!(
            wcx.update(|_, cx| view
                .read(cx)
                .selected
                .is_none_or(|id| view.read(cx).notes.get(id).is_some())),
            "soak seed {seed}: the open note isn't in the notes"
        );
    }
    close(wcx);
    let k = samples.len();
    assert!(
        k >= 10,
        "{k} samples: a soak needs 10 to judge (longer, or a smaller SOAK_EVERY)"
    );
    let warm = samples[k / 10];
    for (i, (name, bound)) in [("MB", SOAK_RSS_MB), ("fds", SOAK_FDS), ("threads", SOAK_THREADS)]
        .into_iter()
        .enumerate()
    {
        let end = samples[k - k / 10..].iter().map(|s| s[i]).max().unwrap();
        assert!(
            end <= warm[i] + bound,
            "soak seed {seed}: {name} grew from {} to {end} (more than {bound})",
            warm[i]
        );
    }
}
