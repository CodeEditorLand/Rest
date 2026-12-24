//! # Compiler::Lifecycle: construction, runs and watching
//!
//! ## Contract
//!
//! - `Fn`: builds a compiler with zeroed totals.
//! - `Run`: the compiler run and its attempt, diagnostic, driver, failure,
//!   summary and walk.
//! - `Watch`: rebuilds one file whenever it is written.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Fn;

pub mod Run;

pub mod Watch;
