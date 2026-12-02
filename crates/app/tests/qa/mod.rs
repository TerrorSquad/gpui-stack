//! QA tools over the whole window (docs/adr/0006): the crawler, the seeded monkey, the model test, accessibility,
//! reachability, the copy lint and click budgets. Each reads the control registry (`gpui_stack_app::qa`).

pub mod a11y;
pub mod budgets;
pub mod copy;
pub mod crawl;
pub mod model;
pub mod monkey;
pub mod reach;
