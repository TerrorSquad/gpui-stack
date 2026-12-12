# GPUI Stack

![The sample notes app, in the light theme](site/img/notes-light.png)

A batteries-included starting point for a native desktop app in Rust: [GPUI](https://www.gpui.rs) through
[gpui-kit](https://github.com/longbridge/gpui-kit), on Linux and macOS. It's for anyone starting a GPUI app who
would rather not discover the hard way what a real one needs. GPUI has little documentation and no starter project;
this is the setup a shipped app ended up needing, with every piece wired up and tested, and one small example
feature (`notes`) showing the pattern to copy for your own domain.

**Extracted from [Mezzotint](https://github.com/TerrorSquad/mezzotint)**, a shipped GPUI app with more than 2,600
tests: its QA tools, screenshot tests, release kit and the lessons in [`docs/lessons.md`](docs/lessons.md), without
its domain.

Synced from Mezzotint fb51fb10 on 2026-12-12. The template's own homepage: <https://gpui-stack.goranninkovic.com/>.

## Quick start

Click **Use this template** on GitHub (or the same from a terminal, below), then follow [`SETUP.md`](SETUP.md): one
rename command and it's yours.

```sh
gh repo create my-app --template TerrorSquad/gpui-stack --private --clone && cd my-app
mise trust && mise install
tools/rename.sh "My App" my-app io.github.me.MyApp me/my-app
mise run app
```

## What's included

- **Workspace**: `crates/core` (headless, no GPUI: domain, edits, files), `crates/app` (the window),
  `crates/cli` (the same data from a terminal). `unsafe` forbidden, pedantic clippy, line-tables-only debug info
  so GPUI's builds stay small.
- **Action registry**: every action is one table row (id, label, sentence, keys, icon). Key bindings, the menu
  bar, toolbar buttons with the bound key in their tooltip, the command palette and Settings' Keys all read
  it. Key overrides per action in `prefs.json`.
- **Command palette**: `⌘K` / `Ctrl+K`, ranked, lists only what works where you are.
- **Undo and redo**: every change is an `Edit` whose apply returns its inverse, through one `apply_edit`.
- **Look**: light and dark themes from one `theme.json`, ten accents (text on each held at WCAG AA), text size,
  whole-window zoom (`⌘=`, `⌘-`, `⌘0`), following the system's appearance.
- **A guide on the website**: Markdown in `docs/guide/` built into `site/` by `tools/site.py` (side list, previous and
  next, screenshots, a light/dark switch), What's new from the changelog with a summary per release, Help (`F1`)
  opening it, and an "Updated to <version>" card once after an update. Its labels and links are checked against the
  code.
- **Settings** with Appearance, Keys and About; `prefs.json` keeps keys it doesn't know.
- **Files**: atomic JSON writes through one layer (`fsio`) that tests can fault: full disk, I/O error, slow disk.
- **Desktop integration**: one running app per user (a Unix socket hand-off), a `gpui-stack://` URL scheme,
  `--install-desktop` (Linux) and `--install-app` (macOS), an update check that ships switched off.
- **Testing**: one integration binary per crate; offscreen screenshots of every screen, light and dark, against
  approved PNGs; and QA tools over a control registry: a crawler, a seeded monkey with shrinking, a model test,
  accessibility names and Tab, WCAG contrast over the theme, reachability, a copy lint and click budgets. Fuzz
  targets on cargo-fuzz.
- **DX**: pinned toolchain and tools in `mise.toml`, sccache, `mise run check` that skips tests on an unchanged
  tree, `mise run quick` for changed crates, git hooks, nextest profiles, cargo-deny, typos, taplo.
- **CI and releases**: GitHub Actions on Linux, every workflow started by hand; release-please; cargo-dist Linux
  archives with sums, an SBOM, `cargo auditable` and attestations; an AppImage (built on Ubuntu 22.04, smoke-tested
  on Ubuntu and Debian) with a version-less download link; the macOS `.app` zips and a Homebrew cask from a script
  run on a Mac.
- **Going public**: a website (`site/`, plain HTML, the GitHub Pages workflow), `SECURITY.md`, `CONTRIBUTING.md`,
  a code of conduct, issue forms and a PR template, gitleaks on every commit and in `check`, and a history scan
  (`mise run scrub`). SETUP.md lists the steps in order.
- **Agent material**: `CLAUDE.md` with the house rules, `.claude/skills/` (gpui-kit, its design guides, app QA),
  [`docs/adr/`](docs/adr/) and [`docs/lessons.md`](docs/lessons.md): GPUI pitfalls and upstream bugs with their
  workarounds.
- **Principles**: [`docs/principles.md`](docs/principles.md), how an app keeps many features and stays simple: the
  philosophy, and the pattern and test that hold each part.

## Commands

| Command | What it does |
|---|---|
| `mise run app` | The window (release build) |
| `mise run dev -- ls` | The CLI |
| `mise run check` | Everything CI checks; skips the tests on a tree that already passed |
| `mise run quick` | fmt, clippy and tests of what changed, and what depends on it |
| `mise run site` | The guide's pages and What's new (`tools/site.py`) |
| `mise run screens` | The screenshot test in a native Linux container (`-- update` approves) |
| `mise run monkey` | Long seeded monkey walks |
| `mise run fuzz -- notes_search` | One fuzz target (nightly) |

## Licence

MIT OR Apache-2.0, at your option ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)), so an app made
from it can take any licence. The gpui-kit skills in `.claude/skills/` are Apache-2.0, from gpui-kit.
