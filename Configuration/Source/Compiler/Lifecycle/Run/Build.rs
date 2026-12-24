//! # Compiler::Lifecycle::Run::Build: build attempt, driver, walk, summary and failure leaves
//!
//! ## Contract
//!
//! - Declares the `Build` children of `Run`: `Attempt`, `Diagnostic`,
//!   `Driver`, `Failure`, `Fn`, `Summary` and `Walk`; each is read from
//!   `Run/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "Attempt.rs"]
pub mod Attempt;

#[path = "Diagnostic.rs"]
pub mod Diagnostic;

#[path = "Driver.rs"]
pub mod Driver;

#[path = "Failure.rs"]
pub mod Failure;

#[path = "Fn.rs"]
pub mod Fn;

#[path = "Summary.rs"]
pub mod Summary;

#[path = "Walk.rs"]
pub mod Walk;
