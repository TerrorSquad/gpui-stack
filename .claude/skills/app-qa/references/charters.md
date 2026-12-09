# Exploratory sessions: charters, notes and tours

The tools catch what can be scripted; a session catches what nobody thought to script. Run one per new or changed
user task before a milestone merges, and one per task before a release.

## A charter

One line: **Explore** <target> **with** <resources> **to discover** <information>. One per user task, the same list
as `tools/qa/budgets.toml`. Time box 45-90 minutes; a charter that turns out bigger splits in two.

Examples, for the template's notes app:

| Task | Charter | Look hard at |
|---|---|---|
| first-start | Explore the first start with no data to discover whether a newcomer knows what to do first | the empty state's words, the first action's reach, Help from there |
| write-note | Explore making, editing and deleting notes to discover whether a mistake is always recoverable | undo after leaving the screen, the deleted note's way back, unsaved text on quit |
| find-note | Explore search with many notes and none to discover whether people find a note without knowing its title | an empty result's state, typing speed, a match's highlight |
| close-dialogs | Explore every dialog, menu and popover with Esc only to discover any surface Esc doesn't close or that loses focus | focus returning to the trigger |

A new feature's charter is written the same way: Explore <its screen or dialog> with <its fixture> to discover
<what its main action promises and whether it keeps it>.

## Session notes

Write as you go, to `target/qa/session-<task>-<date>.md` (or the review file when part of one):

```
Charter:   Explore ... with ... to discover ...
Time box:  60 min, started 14:05      Fixture: ..., light, 1024x700
Setup %:   10   Testing %: 70   Investigating bugs %: 20
Did:       (steps, short)
Saw:       (what happened, with screenshot names)
Bugs:      [sev] screen: what, steps to repeat
Issues:    [sev] questions, confusions, things that aren't bugs but slow people down
Not done:  what the time box didn't reach (the next charter)
```

Debrief: give every bug and issue a severity and triage it (`triage.md`). Ask "could a tool have caught this?"; if
yes, the failing test is the outcome, not a roadmap line.

## Tours (when a charter runs dry)

- **Keyboard tour**: the whole task without the pointer.
- **Bad-day tour**: a full disk, a file that won't read, a wrong folder, a dead network: the fault tests' set-ups.
- **Narrow tour**: 1024 px wide, larger text, zoom 150 %, light and dark.
- **Return tour**: leave mid-task (another screen, quit, a crash) and come back: is the place kept, is it said?
- **Privacy tour**: anything personal in the title, a notification, a log, the clipboard after you're done?
- **Many tour**: one item, then a thousand: does every list, label and count still fit and answer within 100 ms?

An agent can't watch the live window on a Mac; it explores through the harness (a test that opens the screen and
reads the control registry) and the screenshots, and says which in its notes.
