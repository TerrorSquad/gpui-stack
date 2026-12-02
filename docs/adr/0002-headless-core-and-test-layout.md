# 0002. A headless core; one integration-test binary per crate

- Status: Accepted

## Context

Most of an app's rules (its data, its files, what an edit does) don't need a window, and tests of them shouldn't
link GPUI. Integration tests in Cargo build one binary per `tests/*.rs` file, and each links the whole dependency
graph on its own: with GPUI in the graph, dozens of test files meant dozens of huge links. In the app this came
from, 137 test binaries made a test rebuild take minutes and `target/debug` grow past 60 GB; merging them into one
binary per crate made rebuilds about 8x faster and `target/` about 8 GB.

## Decision

- `crates/core`: no GPUI. The domain, its edits (`edits::Edit`, each applying returns its inverse), file writes
  (`fsio`, `store`), paths, the single-instance socket, the update check's pure parts. The CLI uses it too.
- `crates/app`: the window. `main.rs` is thin; everything else is a library so tests drive what ships.
- Each crate has `autotests = false` and one `[[test]] name = "it"`, `tests/it.rs`, whose modules are the test
  files. A new test file is a `mod` there. Own binaries only on purpose (the screenshot test, which starts the real
  renderer).
- Every file write goes through `fsio`, which test builds can fault (full disk, I/O error, slow, vanished) per
  folder; shipped builds call `std::fs` directly. `store::write_atomic` is temp file, sync, rename.
- Test seams live behind features only dev-dependencies turn on (`test-hooks`, `test-support`), each with a
  `*_test_only` test that proves a shipped build doesn't have them.

## Consequences

- Test helpers are shared as `crate::common`, not a `tests/common.rs` binary.
- nextest runs the one binary's tests in parallel processes, so per-test isolation stays.
