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
| `me/my-app` | optional: the repository in links, the release config, the update check, the website's address (`me.github.io/my-app`) and the Homebrew tap (`me/tap`) |

It also renames files whose path holds a name (`packaging/linux/<app id>.desktop`, `packaging/homebrew/my-app.rb.in`)
and writes release files as `My-App-x86_64.AppImage`. It removes `homepage/`, the template's own homepage, so
`pages.yml` publishes your `site/`.

Then replace `crates/app/assets/icon.svg` (and its copy `site/icon.svg`), the copyright line in `LICENSE-MIT`, the
summary in `docs/whats-new.md` (and the date of the metainfo's `<release>`), and the contact
address `security@example.org` in `SECURITY.md`, `CODE_OF_CONDUCT.md` and `site/` (`grep -rn security@example.org`).
The summary in `packaging/linux/*.metainfo.xml` and every `<!-- yours: ... -->` in `site/` are yours to
rewrite too. Review `git diff`, and commit.

## 4. Check it

```sh
mise run check        # everything CI checks
mise run app          # the window
forge install         # optional: the git hooks (fmt on commit, tests on push)
```

On a Mac the screenshot test skips; `mise run screens -- update` (needs Docker) renders the first approved set
into `crates/app/tests/screens/linux/`. Look at them, then commit them.

The approved screenshots are Git LFS files (`.gitattributes`): a repository made from the template gets their
pointers but not always their bytes, and the renamed window draws other text anyway, so render your own set with
`mise run screens -- update` after the rename. `forge install` adds `tools/lfs-push.sh` to the pre-push hook, which
uploads them (forge owns the hook, so git-lfs's own never runs).

## 5. Make it yours

The notes are the example to copy:

1. **Domain** in `crates/core/src/notes.rs`: plain data, a pure search, load and save through `store`.
2. **Changes** in `crates/core/src/edits.rs`: one `Edit` variant per kind of change, `apply` returns the inverse.
3. **Actions** in `crates/app/src/actions.rs`: a row per action, then an `on_action` in `app.rs`'s render.
4. **Screen**: a `Screen` variant, its render, a sidebar row, a route in `tests/qa/crawl.rs`.
5. **Guide**: a page in `docs/guide/` (listed in its `index.md` and in `site::GUIDE`) naming the screen's labels in
   `**bold**`, then `mise run site`; `site/README.md` says how pages and screenshots work.
6. **Tests**: a `mod` in `tests/it.rs`; a walk and a budget row for a new user task.
7. **Promises**: a short list in your README of what the app will never do (no telemetry, no account, nothing
   sent without a click...), each line held by a test where one can be ([`docs/principles.md`](docs/principles.md)).

Read [`CLAUDE.md`](CLAUDE.md) for the rules, [`docs/principles.md`](docs/principles.md) for how to keep the app
simple as it grows, and [`docs/lessons.md`](docs/lessons.md) before fighting GPUI.

## 6. Releases

Every workflow starts only by hand (Actions > Run workflow): `mise run check` and the pre-push hook are the gate. CI
(`ci.yml`) runs on Linux only: macOS minutes are dear, and the Mac build is made on a Mac.

1. Run **Release Please**: it opens a release PR from the conventional commits (the version in `Cargo.toml`,
   `Cargo.lock` and the metainfo, and the metainfo's date on the PR's branch; before 1.0 a breaking change bumps
   the minor version). On its branch, write the version's few lines for people in `docs/whats-new.md` (the
   website's What's new leads with them; `mise run check` fails without them). Merge it, and run Release Please
   again: it tags the release and dispatches `release.yml`.
2. `release.yml` (dist, from `dist-workspace.toml`) builds the Linux archives of the app and the CLI with a
   `.sha256` each, a CycloneDX SBOM, `cargo auditable` binaries and build attestations, on the Rust `mise.toml`
   pins (`.github/build-setup.yml`). It is generated: after changing `dist-workspace.toml`, run `dist generate`
   (`mise run check` fails when they disagree).
3. Run **Release extras** with the tag: it packs that release's binaries into the AppImage
   (`tools/appimage.sh build`), attests it, uploads it twice (`My-App-<version>-x86_64.AppImage` and the version-less
   `My-App-x86_64.AppImage` the website links) with their `.sha256`, and writes the release notes (with the macOS
   rows when the Mac zips are already there: steps 3 and 4 run in either order).
4. On a Mac, `tools/macos-release.sh v1.2.3`: builds both architectures from the tag, packs the `.app` zips with
   their `.sha256`, adds the macOS rows to the notes (unless they're there), and pushes the cask (`packaging/homebrew/*.rb.in`, filled) to
   `<owner>/homebrew-tap`. Make that repository once, empty, before the first release.

Locally: `mise run appimage` builds the AppImage in an Ubuntu 22.04 container (glibc 2.35 is the floor) and
`mise run appimage-smoke` runs it under Xvfb on Ubuntu 22.04 and Debian 12. Both need Docker.

The update check (`crates/core/src/update.rs`) ships off. To turn it on: set `ENABLED`, check `RELEASES_URL`, add
an HTTP client of your choice for the one GET, and a switch in Settings (off by default).

## 7. Going public

In this order (the why is in [`docs/lessons.md`](docs/lessons.md), "Releasing and going public"):

1. **History scan.** `mise run scrub` scans every commit of every ref (secrets, personal paths, emails, big blobs,
   images) into `target/scrub/`. Read `summary.txt`, then the details. A secret that was ever committed is rotated,
   not only deleted.
2. **Contact address.** Replace `security@example.org` everywhere (step 3 above) with one you read; turn on private
   vulnerability reporting in the repository's Settings > Security.
3. **Site and Pages.** Rewrite every `<!-- yours: ... -->` in `site/` and the guide in `docs/guide/` (`mise run
   site`), remake `site/og.png` (`site/README.md`), set
   Settings > Pages > Source to "GitHub Actions", then run the `pages` workflow.
4. **Repository settings.** Make it public; set the description, the website link and the topics; upload
   `site/og.png` as the social preview; protect `main`.
5. **First release.** Steps 1 to 4 of Releases above. The cask and the site's download links only work once the
   repository and its release are public.
6. **Install both on real machines.** The AppImage with the site's `curl` lines on a Linux desktop, the cask with
   `brew install --cask` on a Mac (Open Anyway the first time); open a `my-app://` link in each.
