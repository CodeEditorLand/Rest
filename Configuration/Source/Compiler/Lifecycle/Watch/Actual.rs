//! # Compiler::Lifecycle::Watch::Actual: the real rebuild
//!
//! ## Contract
//!
//! - `WatchActual`: the `Rebuild::WatchRebuild` implementation the watcher
//!   really runs.
//! - `Rebuild::WatchRebuild::Fn(&self, <Options>) -> Result<(),
//!   Failure::RunFailure>`: calls `Run::Attempt` with `Parallel: false` and a
//!   no-op reporter.
//! - Refuses a swallowed compile error: per-file diagnostics come back in
//!   `Failure::RunFailure::Diagnostic` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - It runs sequentially (`Parallel: false`); the loop decides how diagnostics
//!   are reported.

pub mod ImplRebuild;

/// The rebuild the watcher really runs: the same build `compile` runs,
/// sequentially.
pub struct WatchActual;
