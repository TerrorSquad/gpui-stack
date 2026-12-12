# Keyboard

**Settings › Keys** lists every action with the keys bound to it now, by group. The common ones:

| Action | Linux | macOS |
|---|---|---|
| **New note** | Ctrl+N | ⌘N |
| **Search notes** | Ctrl+F | ⌘F |
| **Undo** | Ctrl+Z | ⌘Z |
| **Command palette** | Ctrl+K | ⌘K |
| **Settings** | Ctrl+, | ⌘, |
| **Help** | F1 | F1 |
| **Menu** | F10 | (the menu bar) |

**Help** opens this guide in your browser.

## Changing a key

Add the action's id and the keys you want to `keys` in `prefs.json`, in the data folder:

```json
{ "keys": { "notes.new": ["secondary-shift-n"] } }
```

`secondary` is Ctrl on Linux and ⌘ on a Mac. Quit and Back keep their keys, so there is always a way out.
