---
name: app-qa
description: >-
  QA for this GPUI app's window: running and reading the QA tools (crawler, monkey, model test, click budgets,
  accessibility, reachability, copy lint, contrast, screenshots, fuzzing), the desktop heuristics, a heuristic
  review of the screenshots, and triage of what is found. Load it when asked to check, test, review or QA a screen
  ("check the Settings screen", "is this screen usable"), when a QA test fails ("monkey seed 3 failed",
  "crawl_every_control fails", "click_budgets_hold says over budget", "nothing_buried lists an action"), before a
  release (the heuristic review), or when deciding what to do with a usability finding. Not for writing ordinary
  feature tests (gpui-test) or the design rules themselves (gpui-kit-design-guides, which this skill uses).
---

# App QA

The app checks its window from the outside with deterministic tools, and with judgement where tools can't: a
heuristic review of the screenshots. This skill says which to reach for, how to read what they print, and what
every finding must become.

The one rule: **a finding is not done until it is a failing test, a roadmap line, or an upstream issue**
(`references/triage.md`). A note in a chat is not a finding.

## Pick the job

| You were asked to... | Do this |
|---|---|
| Fix a failing QA test | `references/tools.md`, the tool's section: what it checks, how to rerun one case, its exemption list and when an entry is honest |
| Check one screen | Run its tests, look at its light and dark shots (`mise run screens`), walk it with the heuristics, then triage |
| Review before a release | The heuristic review (`references/heuristics.md`) over `crates/app/tests/screens/linux/`, then triage every severity 3-4 finding |
| Decide what a finding becomes | `references/triage.md` |

## The tools at a glance

All live in `crates/app/tests/qa/` (modules of the one `it` binary) and read the control registry
(`crates/app/src/qa/controls.rs`), which the `chrome` helpers fill as they paint. Run one with
`cargo nextest run -p gpui-stack-app --test it -E 'test(/^qa::<tool>::/)'`.

- `crawl`: every route, every control clicked from a fresh start, every action run; Esc returns, changes undo.
- `monkey`: seeded walks of actions, keys, typing and clicks; a broken invariant is shrunk and printed with its
  seed. `mise run monkey` for long walks.
- `model`: the window against a tiny model (notes count, undo depths).
- `a11y`: every control named; Tab moves focus. Contrast is `look::contrast` over `assets/theme.json`.
- `reach`: every action in the palette or keyed, and handled on every screen it `applies` to.
- `copy`: sentence case, `…` exactly for dialogs, banned words.
- `budgets`: user tasks as walks, held to `tools/qa/budgets.toml`.
- Screenshots: `tests/smoke.rs` (`mise run screens` on a Mac). Fuzzing: `mise run fuzz -- <target>`.
