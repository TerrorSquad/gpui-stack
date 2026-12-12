# Heuristics

## Desktop heuristics (every charter, every review)

| Heuristic | Check | Tool that covers part of it |
|---|---|---|
| Focus and keyboard reach | Every control reachable by Tab, the order follows the screen, focus always visible in both themes, focus returns to the trigger when an overlay closes | `tab_moves_focus` |
| Esc everywhere | Esc closes the topmost surface (dialog, chooser, menu, popover, the filter bar's field) and only that; it never loses typed text silently | crawler (Back returns to Notes) |
| Undo | Every change undoes (`Edit` through `apply_edit`); the toast names what undoes | crawler, model test |
| Empty states | Each list and grid with nothing in it says what goes there and offers the next step (one primary button) | smoke shots |
| Error states | Plain words, what happened and what to do; never codes, jargon or "e.g." | core `store` fault tests; runtime strings are by eye |
| Loading states | Work longer than a frame shows progress and can be left; the window never hangs (`HUNG_FRAME`) | crawler |
| Zoom and Larger text at 1024 px | Toolbars keep their actions, titles truncate last and keep meaning, nothing overlaps or scrolls sideways | by eye at 150 % zoom |
| Light and dark | Both themes readable; no hard-coded colour | contrast tests, smoke `*-dark` |
| Linux and macOS menus | The Mac menu bar's commands exist on Linux too (the palette); keys show the system's modifier | `nothing_buried`, `every_action_listed_or_keyed` |
| Reach | An action is at most 3 clicks (or 2 and a key) from where it applies | `nothing_buried` |
| Copy | Sentence case, verb-first buttons, `…` for a dialog, one word per thing | copy lint |

## Nielsen's ten heuristics

Score each screen 0-4 per heuristic (only problems get written down).

1. **Visibility of system status**: saving, a long task's progress, what is on.
2. **Match between system and the real world**: the user's words, not the code's; keys shown as keycaps.
3. **User control and freedom**: Undo, Esc, Cancel, Back.
4. **Consistency and standards**: one word per thing, the same button order, platform conventions.
5. **Error prevention**: a destructive action looks destructive; a disabled button says why.
6. **Recognition rather than recall**: actions visible or in the palette and menus; keys beside commands.
7. **Flexibility and efficiency of use**: keys for frequent actions, the palette.
8. **Aesthetic and minimalist design**: one primary button per surface, scarce colour.
9. **Help users recognise, diagnose and recover from errors**: the reason in plain words and the next step.
10. **Help and documentation**: the guide one click away (F1), empty states pointing at the next step.

## The gpui-kit design guides

Load the `gpui-kit-design-guides` skill and use its "Design review checklist" (task clear, actions keep their
promise, hierarchy restrained, do less, exact structure, component system, every state and constraint, a real
window) plus "Interface language" and "Interaction states". Cite the section a finding breaks.

## What screenshots can't show

Focus order, motion, timing, hover, sound from a screen reader, how long a step takes. Say so in the review, and
cover them with a walkthrough report or a charter instead.
