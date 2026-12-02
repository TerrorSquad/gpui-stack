# 0004. One action registry; ids are the contract

- Status: Accepted

## Context

Keys, menus, toolbar buttons, a command palette, Help's cheat-sheet and user key overrides all need the same list
of actions, each with a name, a sentence, its keys and a way to run it. Several lists drift.

## Decision

- `crates/app/src/actions.rs` holds `ACTIONS`, one `ActionDef` per user action: a stable `id`, a `label`, a
  one-sentence `description`, default `keys` (GPUI syntax, `secondary-` for Cmd on macOS and Ctrl elsewhere), the
  key `context`, a cheat-sheet `group`, an optional `icon`, where it `applies`, and `make`, which builds the GPUI
  action. Plain structs over GPUI's own actions.
- Key bindings, the menu bar, `chrome::action_button` (icon, tooltip with the bound key, accessible name), the
  palette and the cheat-sheet all read it. A new action is a row first.
- Ids are a contract: `prefs.json` `keys` saves overrides by id, so a rename needs a migration.
- Availability is GPUI's dispatch tree: an action is available where something on the focus path handles it.
- Overrides mask the default keys from that action only (`Unbind`), never window-wide; the way out (Quit, Back) is
  never overridden.
- Help never writes a key out: `{key:<id>}` is filled with the keys bound now.

## Consequences

- The reachability and copy-lint tests can check every action from one table.
