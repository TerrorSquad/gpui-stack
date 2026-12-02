# 0003. Screens checked as screenshots against approved copies

- Status: Accepted

## Context

A layout change, a missing icon or a theme token gone wrong passes every logic test. GPUI can render a window
offscreen (`HeadlessAppContext` with the platform's headless renderer: lavapipe on Linux), but its macOS platform
must start on the main thread, which a test thread never is.

## Decision

- `tests/smoke.rs` draws every screen in light and dark, saves the PNGs in `target/smoke/` and compares each with
  its approved copy in `tests/screens/<os>/`: a pixel counts as changed past 24 per channel, a shot fails past
  0.2 % changed pixels, and the failure leaves `<name>.diff.png` with the changes in red.
- A shot is taken once settled: a fixed number of frames with the executor run between them; a screen that loads
  images also waits until a frame starts no new load and shows its images together (GPUI's atlas packs images
  unpadded in paint order, so tiles arriving over several frames differ by core count).
- On a Mac the test skips and says so; `mise run screens` runs it in a native-architecture Linux container.
  `mise run screens -- update` approves; every changed PNG is looked at before it is committed.

## Consequences

- Approved screens are Linux's; macOS is checked by hand.
- A fresh template has no approved folder yet: the test only saves shots until the first `update`.
