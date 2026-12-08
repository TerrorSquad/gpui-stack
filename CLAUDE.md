# CLAUDE.md

Guidance for Claude Code working in GPUI Stack: a native desktop app (Rust, GPUI through gpui-kit) started from the
gpui-stack template. The example domain is notes; replace it with yours and keep the rules below.

## Commands

- `mise run check`: `cargo fmt --check`, `taplo fmt --check`, `typos`, clippy (`-D warnings`), cargo-machete,
  cargo-deny, nextest (all tests). Run before every commit; when green it stamps the tree's hash in
  `target/.check-stamp` (`tools/tree-hash.sh`), and a later `check` on the same tree skips the tests
  (`tools/check-tests.sh`); `mise run check -- --force` reruns them.
- `mise run quick`: fmt + clippy of the crates changed since HEAD and nextest of them and every crate depending on
  them (`rdeps`), or `mise run quick -- -p gpui-stack-core`. For iterating; it leaves out the slow set.
- `mise run test`: nextest only. `mise run app`: the window (release). `mise run dev -- ls`: the CLI.
- `mise run screens` (`tools/smoke/linux.sh`): `tests/smoke.rs` in a native Linux container (a Mac can't run it);
  `mise run screens -- update` approves the new look: look at every changed PNG.
- `mise run monkey`: long seeded walks. `mise run fuzz -- <target> [seconds]`: nightly, from rustup.
- Hooks (`forge install`): pre-commit runs `cargo fmt`; pre-push (`tools/pre-push.sh`) skips the tests when HEAD's
  tree is the one `check` stamped, else runs nextest's `prepush` profile.
- Parallel agents: one worktree and one build folder each (a shared `CARGO_TARGET_DIR` mixes builds), at most three
  at once. `cargo clean` now and then: a stale `target/` grows huge.
- Rust and every tool version are pinned in `mise.toml`; run `mise install`. Linux builds need
  `libfontconfig-dev libxkbcommon-x11-dev libxcb1-dev libx11-xcb-dev libwayland-dev libvulkan-dev`.

## Layout

- `crates/core`: headless (no GPUI). `notes.rs` and `edits.rs` (the example domain: data, a pure search, every
  change an `Edit` whose apply returns its inverse), `fsio.rs` (every file write; test-hooks faults), `store.rs`
  (atomic JSON), `paths.rs`, `instance.rs` (the single-instance socket, both halves), `update.rs` (the update
  check's pure parts, off by `ENABLED`).
- `crates/app`: the window. `app.rs` (the root view, `apply_edit`, the palette overlay, the screens),
  `actions.rs` (the registry), `chrome.rs` (shared controls), `look.rs` + `look/contrast.rs` + `assets/theme.json`,
  `settings.rs` (Settings and Help screens), `help.rs` (topics, `WHATS_NEW`), `palette.rs` (ranking), `prefs.rs`,
  `undo.rs`, `install.rs`, `assets.rs`, `qa/` (the control registry), `main.rs` (flags, hand-off, run).
- `crates/cli`: `gpui-stack-cli` over the core.
- Docs: `docs/adr/` (decisions), `docs/lessons.md` (GPUI pitfalls and upstream bugs: read before fighting GPUI).
  `docs/principles.md` (how the app stays simple as it grows: read before adding a setting, a toolbar button or a
  mode).
- Skills in `.claude/skills/` (README there): `gpui-kit` for GPUI code, `gpui-kit-design-guides` for any screen or
  UI review, `app-qa` for QA. Load the matching one first; this file wins where they differ.

## Rules

- **Every user action is a registry row first** (`actions::ACTIONS`): id, label, sentence, keys, group, icon,
  `applies`. Its id is a contract (`prefs.json` `keys`): renaming needs a migration. An icon button for an action is
  `chrome::action_button`, never a literal tooltip. The menu bar and palette read the table.
- **Every change goes through `GpuiStackApp::apply_edit`** as one `Edit`, which records its undo and saves off the
  UI thread. Undo is an ordinary edit, never a file copy. Nothing writes around it.
- **Every file write goes through `fsio`** (`fsio_is_the_only_writer`); data files are written atomically
  (`store::write_atomic`). A file that doesn't parse is an error, never replaced with a default.
- **Colours come from `cx.theme()`**, sizes from `look::Metrics` or rems: no hex literals in view code. A new text
  colour gets a `CONTRAST_PAIRS` row.
- **Hover is style-only**: `.hover` refinements, never per-item state or `cx.notify()`.
- **Time in the UI runs on the executor's clock** (`cx.background_executor().now()` / `.timer()`), never
  `Instant::now`, `SystemTime::now` or `thread::sleep`. Disk and slow work on `cx.background_spawn`.
- **Help**: every change that adds, renames or moves a control updates its topic (`help::TOPICS`); a screen label a
  topic names is `**bold**`. Help never writes a key out: `{key:<action id>}`. Every user-visible change gets a
  plain line in `help::WHATS_NEW`, one entry per date, newest first.
- **QA**: a clickable control goes through a `chrome` helper or calls `qa::note` with an accessible name. A new
  `Screen` or Settings page is a route in `tests/qa/crawl.rs` (`needs` won't compile without it). A new user task
  gets a walk in `tests/qa/budgets.rs` and a row in `tools/qa/budgets.toml`. Copy follows the lint's lists; an
  exemption carries its reason. A finding becomes a failing test, a roadmap line or an upstream issue, never only a
  note.
- **Tests**: one integration binary per crate (`tests/it.rs`, `autotests = false`); a new test file is a `mod`
  there. GPUI tests: `#[gpui_kit::test] fn t(cx: &mut TestAppContext)`; never `use gpui_kit::*` in a test module.
  A test over 20 s alone joins the slow set (`.config/nextest.toml`). Test seams sit behind features only
  dev-dependencies turn on, each with a `*_test_only` test.
- `unsafe` is forbidden. Platform calls only through safe bindings; a feature with none is left out on that system.
- An arriving link or later launch never changes data by itself. The update check stays off until
  `update::ENABLED` is set and given a fetch; it never downloads anything.

## Workflow

- Conventional commits. Push only when asked.
- Record significant decisions as ADRs in `docs/adr/`. Comments say why, in plain English. Every behaviour gets a
  test.
- When a bug is in GPUI or gpui-kit, add it to `docs/lessons.md` with the upstream issue and the workaround.
