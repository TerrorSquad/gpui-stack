//! The core's integration tests: one binary (`autotests = false`), each file a module. A new test file is a `mod`
//! here, never a new `[[test]]`: each binary links the whole graph on its own (docs/lessons.md).
#![allow(clippy::unwrap_used, clippy::assert_is_empty, clippy::assertions_on_constants)]

mod edits;
mod fsio;
mod instance;
mod notes;
mod paths;
mod store;
mod update;
