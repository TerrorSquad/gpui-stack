# The QA tools

## Crawler (`qa::crawl`)

Checks: each route in `routes()` draws controls; each noted Button, Toggle, Row and Navigates control is clicked
in a fresh window without a panic; a Navigates control leaves no overlay open; Back twice returns to Notes; every
registry action runs on every route, and a change it makes undoes to the notes as they were.

- A new `Screen` or Settings page doesn't compile until `needs` and `qa::screen_name` have it; add it to
  `routes()`.
- `NEVER_RUN`: actions it must not run (Quit). An entry needs a reason that is about the test harness, never
  "it fails".

## Monkey (`qa::monkey`)

`monkey_ci_seeds` runs 4 seeds x 120 steps. A failure prints `monkey seed N: step i (...): <invariant>` and the
shrunk steps. Reproduce by running `walk(N, 120)`'s steps through `replay`; the fix comes with a regression test
that replays the shrunk walk. A panic (not an invariant) ends the test at once with the seed in the message.

## Model (`qa::model`)

Random New, Delete, Undo, Redo against `Model`. Growing the app: add the state to `Model` and an operation per new
behaviour.

## Accessibility (`qa::a11y`, `look::contrast`)

Every noted control must have a non-empty label: `chrome` helpers take one; a hand-built control calls
`qa::note(id, kind, action, label)`. Contrast pairs are `contrast::CONTRAST_PAIRS`; a new token drawn as text
gets a row.

## Reachability (`qa::reach`)

`nothing_buried` fails when an action's `applies` names a screen where nothing handles it. `BURIED_OK` takes an
entry only with its reason.

## Copy lint (`qa::copy`)

`PROPER` (names that keep capitals) and `BANNED` (with what to say instead). Runtime strings (errors, toasts)
aren't read: keep them to the same words by hand.

## Click budgets (`qa::budgets`)

A walk per user task, its clicks and keys held to `tools/qa/budgets.toml`. Raising a budget is a reviewed diff
with the reason in a comment.

## Screenshots (`tests/smoke.rs`)

Each screen light and dark, compared to `tests/screens/<os>/` (24 per channel, 0.2 % of pixels). A failure leaves
`target/smoke/<name>.diff.png` with changes in red. `mise run screens -- update` approves: look at every changed
PNG before committing it.
