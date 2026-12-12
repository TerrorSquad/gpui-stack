# 0008. The first run: a welcome, hints, a tour and the ☰ menu

- Status: Accepted

## Context

A new window says nothing about where things are, and a Linux desktop has no menu bar to browse. Mezzotint answers
with a welcome card, a first-time hint per screen, guided tours over named controls and a ☰ menu on systems without
a menu bar. The parts that don't depend on its domain are kept here, sized to the notes sample.

## Decision

- **Show me** (`showme.rs`): screens name a control as they draw it (`showme::anchor`), the root forgets every name at
  the start of a frame, and a ring drawn after the screen reads this frame's bounds. One highlight for hints and the
  tour; never a second one.
- **The welcome** (`welcome.rs`): on a first run, a card in the notice slot (never a modal) with the defaults as they
  stand, each changeable there or in Settings, the palette's key as bound now, **Take the tour** and **Start**.
  Either sets `prefs.json` `welcomed`. The update card waits behind it (it shows only once `welcomed` is set).
- **Hints** (`hints.rs`): a pure table, one hint per screen at most (`id`, the anchor **Show me** rings, words with
  `{key:…}`). **Got it** adds the id to `prefs.json` `hintsSeen`; Settings › About's **Show tips again** empties it.
  None under the welcome or during a tour.
- **The tour** (`tours.rs`, pure; `tour_view.rs`): a few steps (at most `MAX_STEPS`) over Show me's anchors. A scrim
  takes every click, the card holds the keyboard (Right or Enter, Left, Tab within, Esc through `app.back`), and every
  way out comes back to the screen it began on. Memory only; nothing is saved. `app.tour`, in the palette and Help.
- **The ☰ menu** (`app_menu.rs`): on every system but macOS, a button at the sidebar's foot and `F10` (`app.menu`)
  open a popup with one submenu per `actions::MENU_BAR` entry, built by `actions::menu`, so a command added there
  reaches both systems. On macOS neither the button nor a handler exists.

## Consequences

- A new screen may add one hint row and anchor its control; a new tour step names an anchor that is drawn
  (`anchors_are_drawn`). The crawler walks the tour and the menu (`crawl_the_tour`, `crawl_the_menu`).
- The popup menu's rows are drawn by gpui-kit, so they are noted when the menu is built (`qa::noted_menu`), not each
  frame.
