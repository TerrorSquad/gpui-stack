# Lessons: GPUI pitfalls, upstream bugs and build traps

What cost time in the app this template came from, with the upstream issue where there is one and the workaround
in use. Check an issue before keeping its workaround: when it is fixed upstream, drop the workaround with a test
that shows the fix.

## GPUI and gpui-kit

- **GPUI's macOS platform can't start on a test thread.** It must be made on the process's main thread, so the
  offscreen screenshot test can't run on a Mac. Workaround: the test skips there and says so; `mise run screens`
  runs it in a Linux container. <https://github.com/zed-industries/zed/issues/67713>
- **The texture atlas packs images unpadded, in paint order.** An image's edge pixels are filtered against its
  atlas neighbours, so images arriving over several frames (how many per frame follows the core count) made the
  same screen differ between a 1-core container and an 8-core machine. Workaround: in screenshot tests, hold the
  images back until all have loaded and paint them together.
  <https://github.com/zed-industries/zed/issues/67729>
- **The test platform panics in `open_with_system`** (`unimplemented!`). Workaround: the monkey never clicks
  controls that open a file or folder with the system. <https://github.com/zed-industries/zed/issues/67734>
- **gpui-kit's `Command` has no accessible-name setter**: its field is named by its placeholder. Workaround: a
  placeholder that says what the field is for; a test that fails when upstream adds a label, so it gets set.
  <https://github.com/longbridge/gpui-kit/issues/4312>. Named by gpui-kit 0.13, so drop the workaround on upgrading:
  <https://github.com/longbridge/gpui-kit/pull/4333>
- **gpui-kit's `Toggle::label` only draws text; the accessible name comes from the tooltip alone.** Workaround: set
  the tooltip to the same words. <https://github.com/longbridge/gpui-kit/issues/4313>. gpui-kit 0.13 names it by
  its label and shows keyboard focus, so drop the workaround on upgrading:
  <https://github.com/longbridge/gpui-kit/pull/4314>
- **`use gpui_kit::*` in a test module shadows `#[test]`** with its own `test` macro, which then recurses. Import
  names explicitly.
- **Changing the `ThemeRegistry` reloads the mode's theme on the next effect flush**, wiping an accent or text size
  just set. Set `Theme::global_mut(cx).light_theme` / `dark_theme` directly instead (`look::apply`).
- **gpui-kit's focus ring is the ring colour at a fraction of its opacity**, under 3:1 on the backgrounds (WCAG
  1.4.11). Set `focus_ring = false`: its controls then draw a 1 px line in the full ring colour.
- **`InputState::set_value` emits no `Change`.** Refresh fields from the model after undo or a selection; don't
  rely on the event.
- **An input's own bindings win inside it**: a deeper key context's binding is found first, so `secondary-z` is the
  field's undo while typing and the app's undo elsewhere. No extra context predicate is needed.
- **Time in the UI runs on the executor's clock** (`cx.background_executor().now()` / `.timer()`), which tests move
  with `advance_clock`. `Instant::now`, `SystemTime::now` and `thread::sleep` in view code make tests flaky.
- **The test platform's keychain is always empty**: test key precedence as a pure function.
- **Register the app's `AssetSource` wherever a window opens** (`main.rs`, `tests/smoke.rs`): without it every icon,
  the checkbox tick among them, is blank. `app_assets_load_every_named_icon` checks the list.
- **gpui-kit 0.13 opens a window later**: `open_window` returns a task. A `main` that checked "is a window open?"
  right after asking for one exited on every launch, and no test saw it: headless tests never run `main`. Await the
  task and decide on its answer; keep one smoke test that launches the real binary.
- **A `cx.notify()` while a frame is being drawn asks for no frame.** A view that learns its size in paint (a canvas,
  a split pane) then draws nothing new until something else asks, often until the pointer moves. Ask for the next
  frame: `window.on_next_frame(move |_, cx| view.update(cx, |_, cx| cx.notify()))`. Offscreen screenshot tests draw
  frame after frame, so they hide it; test that `Window::simulate_next_frame` reports a frame wanted after the size
  changes.
- **With nothing focused, a key reaches none of the root's handlers**: GPUI dispatches from the focused element up.
  The root keeps its own `FocusHandle` and takes the keyboard when the screen changes (what had it left with the old
  screen), so app-wide keys work everywhere.
- **The root's app-wide keys still fire under a dialog, menu or palette**: a click on the screen behind was blocked
  but a key changed it. The root's listeners do nothing while an overlay holds the keyboard (Esc and the overlay's
  own key aside); a test opens every overlay and presses every navigation key.
- **An overlay drawn in the normal flow paints under later siblings**, and what is under it takes its clicks. Draw
  popovers and rings with `deferred(..)`, give a backdrop `occlude()`, and close on a press outside the card so the
  press reaches nothing below.
- **Hover reports are unreliable at the edges.** After the pointer leaves the window GPUI says "not hovered", then
  the next frame says "hovered" again from the last position it saw; a redraw with the pointer still can say "not
  over". Where hover state matters, also check `window.mouse_position()` against the bounds, or remember the pointer
  left until the next move inside.
- **The image atlas keeps every image ever painted.** Scrolling a large grid held gigabytes of GPU memory. Keep
  decoded images in a bounded LRU and hand what falls out to `window.drop_image` on the next frame; count the drops
  in a test hook.
- **`TextSystem::all_font_names()` includes GPUI's virtual families** (names starting with `.`, `.SystemUIFont`
  among them) and symbol and emoji families. Offer only families that draw Latin text (check a glyph), and check a
  saved family again on load: it may not be installed on this machine.
- **The test platform's window starts inactive**, unlike a real one: call `window.activate_window()` in tests where
  focus or "window in front" matters. Its `minimize_window` is `unimplemented!()`: put minimising behind a
  `test-support` seam that counts calls.
- **Headless test contexts run a fake clock**: an executor timer never fires until the test calls `advance_clock`.
  A screenshot that waits on a timer must move the clock, or it shoots the state before.
- **GPUI's scroll-wheel delta is positive when scrolling up** (a browser's `deltaY` is the opposite).
- **Trackpad gestures differ by platform**: Wayland sends every trackpad event as `Moved`, with no start or end
  phase, and macOS sends momentum after `Ended`. End a swipe on a pause (on the executor's clock), not on a phase.
- **X11 can report a window's new size before the window manager's full-screen state.** Don't infer full screen
  from the size; remember that full screen was seen before leaving it.
- **A slow call after a visible change needs the change drawn first.** Reading the clipboard can wait seconds on
  another program; nest two `on_next_frame` callbacks so the call runs after the frame that shows the change.
- **Controls noted by a view other than the root can outlive it.** A closed popup menu's rows stayed in the QA
  registry, matched drawn buttons by label, and a seeded monkey walked differently on replay. Match noted controls
  by id and only to elements drawn this frame; gpui-kit before 0.13 drew menu separators as unnamed menu items, so
  treat a separator as nothing to click.
- **A small image drawn larger than its pixels picks up a fringe from its atlas neighbour.** GPUI packs images up
  to 512 px a side into shared textures, edge to edge with no gap, and samples them linearly, so the outer edge
  blends half a texel of whatever lies beside it, which depends on what was loaded before: screenshots flip
  between a soft and a sharp edge. Workaround: draw such an image through a copy with its edge pixels repeated
  once, one texel larger and clipped back to its box; a larger image gets a texture of its own and is drawn as is.
  Related: <https://github.com/zed-industries/zed/issues/67729>
- **`stat` of a path on a dead network mount or a pulled drive blocks**, for as long as the system likes. Never look
  at a remembered path (a recent file, the last folder) on the UI thread: draw the rows as remembered, check the
  folders on `cx.background_spawn`, and let the answer land only on the screen that asked.
- **A wheel over a scroll box that has reached its end scrolls the box's parent**, so a long text field inside a
  scrolling column moves the whole screen. Where the field holds more than it shows, stop the scroll event's
  propagation in an `on_scroll` around it; a field whose lines all show leaves the wheel to the screen.
- **A clock in a screenshot changes every approved copy with the hour.** Text that reads the time (a cover's clock,
  "today at 14:05") returns a fixed value under `test-support`.
- **Randomness in the UI breaks a seeded walk's replay** (a "surprise me", a shuffled order). Draw from a sequence
  seeded per window: random when shipped, a fixed seed under `test-support` (splitmix64 is a few lines).

## Builds and tests

- **One integration-test binary per crate.** Each `tests/*.rs` links the whole graph (GPUI) on its own: 137 test
  binaries made a one-line change relink dozens of huge binaries (148 s to rebuild after touching the app, 62 GB of
  `target/debug`). One `tests/it.rs` per crate: 18 s and about 8 GB.
- **Stale `target/` grows huge after renames**: `cargo clean` now and then (148 GB to 12 GB once).
- **A shared `CARGO_TARGET_DIR` mixes builds.** Parallel worktrees or agents each need their own build folder; at
  most three at once. sccache (`mise.toml`) still shares compiled dependencies across them.
- **Never emulate x86 on Apple silicon for builds or screenshots; run containers natively and do heavy Linux
  packaging on a real Linux machine.** Emulated amd64 builds (AppImage, Flatpak) took over an hour each on a Mac.
  `tools/smoke/linux.sh` uses no `--platform` flag, tags its image `<name>-$(uname -m)` and builds into
  `target/linux-$(uname -m)`.
- **Don't inline a container image with a content-hashed tag.** One rebuilt the whole image on every `mise.toml`
  edit and left about 20 GB of stale images. A real `tools/smoke/Dockerfile`, one fixed tag, built every run from
  the layer cache, with only `mise.toml`'s `[tools]` table as the build context.
- **macOS checks a freshly built executable on its first launch** (seconds for a GPUI binary). A test that times a
  launch (a hand-off within 2 s) must launch the binary once, untimed, first.
- **Timing tests are load-sensitive**: a 2 s limit that is right in the product can fail on a machine saturated by
  parallel builds. Give such a test spaced retries in `.config/nextest.toml` rather than loosening the limit.
- **AddressSanitizer on macOS can't link some crates' static constructors** ("initializer pointer has no target").
  `tools/fuzz.sh` runs without a sanitizer there; Linux keeps ASan. <https://github.com/dtolnay/inventory/issues/90>
- **Linux builds need headers**: `libfontconfig-dev libxkbcommon-x11-dev libxcb1-dev libx11-xcb-dev libwayland-dev
  libvulkan-dev`, and `mesa-vulkan-drivers` (lavapipe) to render headless.
- **Flatpak refuses a wildcard inside a D-Bus name element** (`--own-name=org.kde.StatusNotifierItem-*`); a tray
  needs `--own-name=org.kde.*`.
- **A `.app` from an archive is quarantined, and since macOS 15 right-click › Open no longer gets past it.** An
  unsigned app is opened once with System Settings › Privacy & Security › **Open Anyway** (after a first refused
  launch), or `xattr -dr com.apple.quarantine /Applications/<App>.app`. Say so in the README, the cask's caveat and
  the site until you sign and notarise.
- **The release profile decides most of the binary's size**: fat LTO, one codegen unit and `strip` took a GPUI app
  from 180 MB to 104 MB (panics can still unwind). Hold it with a size check in CI so a dependency can't creep it up.
- **Committed prebuilt artifacts (wasm fixtures) compared byte for byte differ with and without `rust-src`**: with it,
  rustc points std's paths at the sysroot's copy, which a sysroot remap turns into a different path than without it.
  Remap the sysroot's copy back to `/rustc/<commit>` so both builds give the same bytes.
- **Real crypto costs make slow tests**: a 64 MiB key-derivation per test added minutes. A cheaper cost behind a
  feature only dev-dependencies enable, plus a test that the shipped build uses the real one.
- **std's stdin is a process-wide buffer** that keeps whatever it read, a passphrase included, for the whole run.
  Read secrets from fd 0 directly into a buffer that is wiped on drop.
- **rustix's `mknodat` can't make a FIFO on macOS**; tests that need a named pipe call `mkfifo`.
- **Software Vulkan (lavapipe) grows RSS while drawing** with every image dropped and the app's own accounting flat:
  its atlas pages. Memory benches measure the app without drawing, with drawing as an opt-in run to look at.
- **A crawler's digest of the data on disk must wait for background workers** a step started: a save that lands
  after the step's digest on a busy machine is blamed on the next step. Wait (bounded) for them to go idle first.
- **A monkey that checks undo must close a dialog first**: undo waits while a dialog holds the keyboard, by design,
  so a step that recorded an edit and left a dialog open looked like a failed undo. Press Esc as a person would.
- **tract runs single-threaded by default**, leaving a model 3-4 times slower than it need be. Turn on
  `tract-linalg`'s `multithread-mm` and set one process-wide executor, once, on half the cores, 1 to 4: every model
  and thread then shares it rather than each starting its own pool.
- **Cargo unifies features across the whole build**: naming a backend in one crate (flate2's `zlib-rs` for zip, say)
  switches it for every other user of that crate (png, tiff, usvg). Name the feature that leaves the backend
  others already chose (`deflate-flate2`), and check `cargo tree -e features -i <crate>` after.
- **Bind the keys once per test, not once per window.** `cx.bind_keys` adds every binding again, and a test that
  opens a window per control (the crawler) grew a keymap every tooltip, palette row and key list searches: the
  crawler went quadratic and past nextest's 5 minutes. Also close each window after use (`window.remove_window()`):
  a theme change redraws every window still open, and state the app keeps once (the tour's card placement, a
  global) is fought over by two windows in a tour: each re-places the card the other just placed, and
  `run_until_parked` never returns (the monkey hung on it until each walk closed its window).

## Linux, headless and packaging

- **Compare screenshots only on the renderer that approved them.** The approved copies come from a container
  (lavapipe, its fonts); a desktop that gains a headless renderer (a Mesa upgrade is enough) draws the same screens
  with its own GPU and fonts, and every shot "changes". Compare only where `CI` is set, which the container and
  GitHub set; natively, draw and check the screens but neither compare nor approve.
- **GPUI always takes the X server's 32-bit (ARGB) visual**, and on Mesa before 24 (Ubuntu 22.04, Debian 12)
  lavapipe presents nothing into such a window: it stays black. Hardware drivers are fine. Under Xvfb, start it with
  `-extension Composite`: with no ARGB visual GPUI takes the 24-bit one.
- **A root container leaves root's files in your checkout.** The screens container runs as root (mise lives in
  `/root`), so its shots, approved screens and build folder came back root-owned and the next native run couldn't
  write them: `tools/smoke/linux.sh` chowns them back to you on exit, pass or fail.
- **`xvfb-run` as a container's PID 1 never gets Xvfb's ready signal** and hangs: `docker run --init`.
- **Ubuntu 22.04's Vulkan loader reads only `VK_ICD_FILENAMES`**; set it beside `VK_DRIVER_FILES`.
- **An AppImage can't mount in a container** (no FUSE): run it with `APPIMAGE_EXTRACT_AND_RUN=1`. Build it on the
  oldest distribution you support: its glibc is the floor.
- **A window-level platform setting belongs to that window.** Closing and reopening the window (from a tray or the
  Dock) makes a new one: apply such settings (macOS's hide from screen sharing, say) when a window attaches and
  again on its first frame.

## Releasing and going public

- **Check the name before it spreads.** Search domains, GitHub, crates.io, the app stores, similar apps and the
  trademark registers before the name goes into crate names, the app id, the URL scheme and the keychain. A rename
  after release touches all of them, and some (on-disk format labels, keychain entries, a plugin ABI) can never change
  without breaking existing users: keep those under the old name and record which in an ADR.
- **release-please starts at 1.0.0 unless told otherwise**: set `"initial-version": "0.1.0"` in
  `release-please-config.json` before the first release PR.
- **release-please's Cargo.lock `jsonpath` must name every workspace crate** that shares the version; a crate left
  out keeps its old version in the lock, and a later `--locked` build of the tag fails.
- **Don't build a release tag with `--locked` from a script** unless the lock on the tag is known current: the
  release PR bumps `Cargo.toml` and the lock together only when the `jsonpath` above is complete.
- **release-please moves a version, not the date beside it**: a metainfo's `<release date>` stays the last
  release's. Date it in the same workflow on the release PR's branch (`steps.release.outputs.pr`).
- **GitHub Actions evaluates a skipped step's `env:`**, so `fromJSON(steps.x.outputs.pr).field` fails a run where
  the output is empty even though the step never runs. Guard it: `fromJSON(steps.x.outputs.pr || '{}')`.
- **Before 1.0, release-please bumps a breaking change to 1.0.0** unless `"bump-minor-pre-major": true` is set.
- **A workflow started by `workflow_dispatch` never fires another's `workflow_run`.** With every workflow started by
  hand, chain them explicitly (`gh workflow run`, an `actions: write` permission) or run the next one by hand with
  the tag as an input.
- **A `RUSTFLAGS` in `mise.local.toml` (mold, say) replaces a script's own `RUSTFLAGS`**, silently. A script that
  needs its flags (a reproducible wasm build) sets `CARGO_ENCODED_RUSTFLAGS`, which wins, joining with `\x1f`.
- **Cargo skips a `[[bin]]` whose `required-features` are off** and says so only when it is named:
  `cargo build --bin <name>` needs `--features <feature>` too.
- **macOS's awk refuses a newline in a `-v` value.** Pass multi-line text to awk through the environment
  (`ROWS=$rows awk '... ENVIRON["ROWS"] ...'`); GNU awk accepts both, so it only fails on the Mac.
- **Give a release asset a version-less copy** (`App-x86_64.AppImage`) so
  `https://github.com/<owner>/<repo>/releases/latest/download/<name>` is a link that never goes stale, for the site's
  download button and a `curl` line.
- **GitHub Pages' address follows the repository's name**: a rename moves the site, and the old address doesn't
  redirect. Update every link to it (README, metainfo, the cask, the app's About) in the rename.
- **Building macOS in CI is the dearest minute GitHub sells.** Build Linux in CI and the Mac release on a Mac with a
  script (both architectures, the zips, their `.sha256`, the cask pushed to a tap) from the tag.
- **A distribution's package registry can close to new accounts** (the AUR did): don't make a release depend on an
  account you don't have yet. An AppImage, a tarball and a Homebrew tap need only GitHub.
- **Before going public, scan the whole history** (gitleaks over every commit) and read what it finds; a secret that
  was ever committed is rotated, not just deleted. Keep private notes in a separate private repository from day one.

## Filing upstream

When the cause is in a dependency, reproduce it with the library's own example, search for an existing issue, then
file a minimal report with versions and no private paths or data, and link it from the workaround's comment.
