# 0007. The guide and What's new live on the website

- Status: Accepted
- Amends: [0004](0004-action-registry.md) (the cheat-sheet is Settings' Keys)

## Context

Help was Rust: topics with Markdown-ish bodies in `help.rs`, a Help screen with the topics, a cheat-sheet and a
`WHATS_NEW` table. Every user-visible change meant editing Rust prose and rebuilding the app, and as an app grows
the prose and the tests holding it to the screens grow with it. Mezzotint moved its help to its website, as editors
such as Zed and VS Code do: a short card in the app after an update, the full notes and the guide online.

## Decision

- **The guide is Markdown** in `docs/guide/` (`index.md`, which groups and orders the pages, and a page per area).
  `tools/site.py`, a small standard-library script, builds `site/guide/*.html` in the site's look (a side list of
  every page, previous and next, a screenshot a page names) and `site/whats-new.html`: each release's few lines for
  people from `docs/whats-new.md`, then the changelog's list folded. The guide's pages are committed and
  `--check` (in `mise run check`) fails when one is stale, a link is broken, or the newest release has no summary.
  What's new is built by the `pages` workflow, since release-please changes the changelog in its own pull request.
- **One opener:** `site::open(page)` opens `site::PREFIX` plus a page in `site::GUIDE` (checked against
  `docs/guide/`, `guide_links_exist`) or `whats-new` with a version anchor, on a click only. `PREFIX` and
  `tools/site.py`'s `BASE` are one address (`site_prefix_pinned`).
- **Where Help goes:** Help in the sidebar, the menu bar, the palette and `F1` open the guide's index. A label the
  guide bolds is a label the window draws (`guide_labels_exist`).
- **The update card:** when the running version is newer than `prefs.json` `lastVersion`, the window shows
  "Updated to <version>" with **What's new** (that version's notes on the site) and **Dismiss**; either records the
  version. Not on a first run (the version is remembered, and written with the next save), not after a downgrade.
  About has **What's new** too.
- **What stays in the app:** the keys, in Settings' Keys, grouped and as bound now.
- **The template's own homepage** (`homepage/`, built from SETUP.md and the docs by `homepage/build.py` with the
  same builder) is published instead of `site/` only in the template's repository; `tools/rename.sh` removes it.

## Consequences

- The prose is edited and reviewed as Markdown, with no rebuild of the app.
- The guide needs a network and a browser, and describes the newest release rather than the one installed.
- Labels are held loosely: `guide_labels_exist` finds each bold label in the source, not on its screen. A renamed
  control still fails it; a label moved to another screen doesn't.
- In the template's own repository Pages serves the homepage, so `pages.yml` publishes the sample's `site/` under
  `app/`, and `homepage/guide/*.html` and `homepage/whats-new.html` (made by `homepage/build.py`) send the sample
  app's Help addresses there.
