# 0001. The window is GPUI through gpui-kit, pinned

- Status: Accepted

## Context

A native desktop window on Linux and macOS that stays smooth with large lists. Zed's GPUI renders on the GPU
(wgpu/Vulkan on Linux, Metal on macOS) and has virtualised lists, but upstream is a git dependency that moves with
Zed. gpui-kit republishes a GPUI snapshot on crates.io (`gpui-pre`) with a component library (buttons, inputs,
selects, themes) and test support.

## Decision

- The app crate depends on `gpui-kit = "0.11.0"` from crates.io only, exactly pinned in `[workspace.dependencies]`.
  It imports through `gpui_kit::…` and never lists `gpui` itself.
- Every bump of gpui-kit is its own reviewed change, with the test suite and the screenshots run; `docs/lessons.md`
  records what broke before.
- `unsafe` is forbidden in our crates (`[workspace.lints]`): platform features come only through safe bindings, and
  a feature with none is left out on that system.

## Consequences

- A big first build (minutes, gigabytes of `target/`): the dev profile keeps line tables only for our code and no
  debug info for dependencies; sccache shares compiled dependencies across worktrees.
- Linux builds need fontconfig and xcb/xkbcommon headers; CI installs them, plus lavapipe to render headless.
- We follow gpui-kit's releases rather than Zed's main branch.
