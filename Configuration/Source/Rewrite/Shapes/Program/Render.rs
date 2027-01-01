//! # Rewrite::Shapes::Program::Render: Render category router
//!
//! ## Contract
//!
//! - Declares the `Render` categories `Output` (template, header strip, render
//!   and render program), `Scripts` (script lines, fill scripts, host invoke
//!   expression, describe and locate); each category router declares its
//!   children from `Render/<Child>.rs`.
//! - Public re-export contract: `pub use Output::*;`, `pub use Scripts::*;`
//!   preserve every old path `Render::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Output;

pub mod Scripts;

pub use Output::*;

pub use Scripts::*;
