//! # Compiler::Lifecycle::Run::Source: one-file compile and import-rebase leaves
//!
//! ## Contract
//!
//! - Declares the `Source` children of `Run`: `One` and `Rebase`; each is read
//!   from `Run/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "One.rs"]
pub mod One;

#[path = "Rebase.rs"]
pub mod Rebase;
