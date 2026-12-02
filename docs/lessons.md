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
  <https://github.com/longbridge/gpui-kit/issues/4312>
- **gpui-kit's `Toggle::label` only draws text; the accessible name comes from the tooltip alone.** Workaround: set
  the tooltip to the same words. <https://github.com/longbridge/gpui-kit/issues/4313>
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
- **A `.app` from an archive is quarantined**: unsigned builds need right-click, Open on first launch (or
  `xattr -dr com.apple.quarantine`), until you sign and notarise.

## Filing upstream

When the cause is in a dependency, reproduce it with the library's own example, search for an existing issue, then
file a minimal report with versions and no private paths or data, and link it from the workaround's comment.
