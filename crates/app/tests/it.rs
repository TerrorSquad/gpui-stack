//! The app's integration tests: one binary (`autotests = false`), each file a module. A new test file is a `mod`
//! here, never a new `[[test]]`: each binary links GPUI on its own (docs/lessons.md). `smoke` is its own binary on
//! purpose (the real renderer).
#![allow(clippy::unwrap_used, clippy::assert_is_empty)]

mod common;

mod actions;
mod features;
mod install;
mod look;
mod onboarding;
mod palette;
mod prefs;
mod qa;
mod release;
mod rename;
mod site;
mod third_party;
mod undo;
mod window;
