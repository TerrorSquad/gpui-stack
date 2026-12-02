# 0006. Theme from one file; QA tools over a control registry

- Status: Accepted

## Context

Colours scattered as literals drift between light and dark and fail contrast. A window's usability problems (an
unnamed button, an action nobody can reach, a dead end) slip past feature tests.

## Decision

- **Theme.** The neutral palette is `crates/app/assets/theme.json` (gpui-kit's theme schema, a light and a dark
  theme). `look::apply` loads the mode's theme, then sets the accent (ten presets, text on the fill held at 4.5:1),
  text size, zoom and radii over it. View code takes colours from `cx.theme()` and sizes from `Metrics` or rems; no
  hex literals in view code. The mode follows the system unless the owner chose one. WCAG AA pairs over the file
  are a test (`look::contrast`).
- **Hover is style-only**: `.hover` refinements, never per-item state or `cx.notify()`.
- **Zoom** (`secondary-=`/`-`/`0`) scales the rem and the chrome's geometry, 50-200 % in steps of 10.
- **Control registry.** The `chrome` helpers note each control's id, kind, action and accessible name as they paint
  (`qa::note`, `test-support` builds only; a no-op otherwise). The QA tests read it: a crawler clicking everything,
  a seeded monkey with shrinking, a model test, accessibility names and Tab, reachability, a copy lint and click
  budgets.

## Consequences

- A hand-built clickable control must call `qa::note` or the tools don't see it.
- A finding becomes a failing test, a roadmap line or an upstream issue, never only a note.
