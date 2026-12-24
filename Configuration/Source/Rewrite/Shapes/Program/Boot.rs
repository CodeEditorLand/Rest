//! # Rewrite::Shapes::Program::Boot: Boot category router
//!
//! ## Contract
//!
//! - Declares the `Boot` categories `Programs` (live and embedded boot
//!   programs, steps, main and apply), `Steps` (listeners, config resolution,
//!   backfill, import module and import done); each category router declares
//!   its children from `Boot/<Child>.rs`.
//! - Public re-export contract: `pub use Programs::*;`, `pub use Steps::*;`
//!   preserve every old path `Boot::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Programs;

pub mod Steps;

pub use Programs::*;

pub use Steps::*;
