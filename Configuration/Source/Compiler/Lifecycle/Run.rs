//! # Compiler::Lifecycle::Run: one build over a selected root
//!
//! ## Contract
//!
//! - `Attempt(<Options>, <Parallel>, <Report>) -> Result<(),
//!   Failure::RunFailure>`: walks the roots (`Walk`), compiles every file
//!   (`Driver`), prints the summary (`Summary`) and returns the verdict.
//! - `Fn(<Options>, <Parallel>) -> anyhow::Result<()>`: calls `Attempt` with a
//!   stderr reporter and converts its failure to an `anyhow` error.
//! - Refuses a build with no root: returns `Failure::RunFailure::Pipeline`
//!   (mechanism: `Result`).
//! - Refuses a failed file as success: any diagnostic makes `Attempt` return
//!   `Failure::RunFailure::Diagnostic` and `Fn` return `Err` (mechanism:
//!   `Result`).
//! - `MUST` report concurrent work in file order (mechanism: `Driver` sorts by
//!   index).
//! - Declares two category routers and re-exports each so `Run::<Child>` keeps
//!   naming every leaf directly:
//!   - `Build`: `Attempt`, `Diagnostic`, `Driver`, `Failure`, `Fn`, `Summary`
//!     and `Walk`.
//!   - `Source`: `One` and `Rebase`.
//!
//! ## Limits
//!
//! - A declaration file (`.d.ts`) is skipped by `Walk`.
//! - `Parallel` caps workers at the machine parallelism or 16, whichever is
//!   smaller; a single-core machine takes the sequential path.

pub mod Build;

pub mod Source;

pub use Build::*;
pub use Source::*;
