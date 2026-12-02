//! QA tooling inside the window: the control registry (`controls`), which the shared builders feed as they paint,
//! so tests can list, name-check and click every control. Everything here is a no-op without `test-support`, which
//! only dev-dependencies turn on (`test_support_test_only`): a shipped window keeps no list.

pub mod controls;

#[cfg(feature = "test-support")]
pub use controls::{Control, noted};
pub use controls::{Kind, begin_frame, note, screen_name};
