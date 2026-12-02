//! GPUI Stack's headless core: everything that isn't drawing. No GPUI here, so the CLI and the tests use it without
//! a window, and its rules are tested as plain Rust.
//!
//! The example domain is a small notes store (`notes`, `edits`); the rest (`fsio`, `store`, `paths`, `instance`,
//! `update`) is app-independent plumbing to keep when you replace notes with your own domain.

pub mod edits;
pub mod fsio;
pub mod instance;
pub mod notes;
pub mod paths;
pub mod store;
pub mod update;

/// The app's name as people see it. `tools/rename.sh` rewrites it.
pub const APP_NAME: &str = "GPUI Stack";
/// The binary's name, the URL scheme and the folder names.
pub const APP_SLUG: &str = "gpui-stack";
/// Environment variables the app reads start with this.
pub const ENV_PREFIX: &str = "GPUI_STACK_";
