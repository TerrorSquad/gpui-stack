# Setting up your app from GPUI Stack

## 1. Get the code

It's a GitHub template repository: make your own repo from it rather than forking.

```sh
gh repo create my-app --template TerrorSquad/gpui-stack --private --clone && cd my-app
```

## 2. Tools

[mise](https://mise.jdx.dev) installs the pinned Rust and every cargo tool:

```sh
mise trust && mise install
```

On Linux, GPUI also needs: `sudo apt install libfontconfig-dev libxkbcommon-x11-dev libxcb1-dev libx11-xcb-dev
libwayland-dev libvulkan-dev mesa-vulkan-drivers`.

## 3. Rename

One command, on a clean tree:

```sh
tools/rename.sh "My App" my-app io.github.me.MyApp me/my-app
```

| Argument | Becomes |
|---|---|
| `"My App"` | the name people see: window title, menu, desktop entry, theme names |
| `my-app` | the binary, crate prefix (`my-app-core`, `my-app-app`, `my-app-cli`), the URL scheme `my-app://`, folders, `MY_APP_*` variables |
| `io.github.me.MyApp` | the desktop file and the macOS bundle id |
| `me/my-app` | optional: the repository in links, the release config and the update check |

Then replace `crates/app/assets/icon.svg`, the copyright line in `LICENSE-MIT`, and the What's new entry in
`crates/app/src/help.rs`. Review `git diff`, and commit.

## 4. Check it

```sh
mise run check        # everything CI checks
mise run app          # the window
forge install         # optional: the git hooks (fmt on commit, tests on push)
```

On a Mac the screenshot test skips; `mise run screens -- update` (needs Docker) renders the first approved set
into `crates/app/tests/screens/linux/`. Look at them, then commit them.

## 5. Make it yours

The notes are the example to copy:

1. **Domain** in `crates/core/src/notes.rs`: plain data, a pure search, load and save through `store`.
2. **Changes** in `crates/core/src/edits.rs`: one `Edit` variant per kind of change, `apply` returns the inverse.
3. **Actions** in `crates/app/src/actions.rs`: a row per action, then an `on_action` in `app.rs`'s render.
4. **Screen**: a `Screen` variant, its render, a sidebar row, a route in `tests/qa/crawl.rs`.
5. **Help**: a topic in `help.rs` naming its labels in `**bold**` and its keys as `{key:<id>}`, a `WHATS_NEW` line.
6. **Tests**: a `mod` in `tests/it.rs`; a walk and a budget row for a new user task.
7. **Promises**: a short list in your README of what the app will never do (no telemetry, no account, nothing
   sent without a click...), each line held by a test where one can be ([`docs/principles.md`](docs/principles.md)).

Read [`CLAUDE.md`](CLAUDE.md) for the rules, [`docs/principles.md`](docs/principles.md) for how to keep the app
simple as it grows, and [`docs/lessons.md`](docs/lessons.md) before fighting GPUI.

## 6. Releases

Every workflow starts only by hand (Actions > Run workflow): `mise run check` and the pre-push hook are the gate.
Run release-please to open a release PR from conventional commits; merge it and run release-please again, which tags
the release and dispatches `release.yml` (cargo-dist), which attaches archives for macOS (Apple silicon and Intel)
and Linux. To run CI on every push or pull request instead, add those triggers to `ci.yml`. Edit
`dist-workspace.toml` (installers, Homebrew tap) and run `dist generate` after.

The update check (`crates/core/src/update.rs`) ships off. To turn it on: set `ENABLED`, check `RELEASES_URL`, add
an HTTP client of your choice for the one GET, and a switch in Settings (off by default).
