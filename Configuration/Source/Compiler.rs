//! # Compiler: one file from source text to JavaScript
//!
//! ## Contract
//!
//! - `Struct { Config, Metric, Clock }`: the typed options, the shared running
//!   totals and the monotonic clock every per-file phase span reads.
//! - `Struct::Fn(Config) -> Struct`: builds a compiler with zeroed totals and a
//!   fresh `Hosted::Time::System_Clock::System_Clock`; `Struct::With_Clock(Config, Clock)`
//!   injects a `Hosted::Time::Clock::Clock` (tests pass a `Manual_Clock`).
//! - `Compile(&self, <FilePath>, <Input>, <Output>) -> Result<String>`: parses,
//!   transforms, generates and emits one source in a single scope, writes the
//!   output and map, records `Count`/`Elapsed`/`Waiting` on success and `Error`
//!   on failure, and returns the lossy output path (`anyhow::Result<String>`).
//! - `MUST NOT` let the AST outlive its allocator: parse, transform and
//!   generate share one scope (mechanism: `Stage::Parse::Compile` owns the
//!   `Allocator`).
//! - Refuses a stage failure: parse, transform, codegen or write errors return
//!   an `anyhow` error naming the stage (mechanism: `Result`/`?`).
//!
//! ## Limits
//!
//! - A failed compile increments `Metric.Error` only; `Count`, `Elapsed` and
//!   `Waiting` are updated for successful compiles.
//! - A poisoned metric mutex is recovered through `Hosted::Poison::Recover::Fn`
//!   so one panic does not cascade into every later compile.

/// The build script's content-addressed compile cache, for library tests.
pub mod BuildCache;

pub mod Lifecycle;

pub mod Metric;

pub mod Output;

pub mod Stage;

/// The OXC compiler: options, totals, and the compile run.
pub struct RestCompiler {
	/// The typed options every file is compiled under.
	pub Config: Configuration::Request::Compiler::RequestCompilerRow,

	/// The running totals a build reports.
	pub Metric: Arc<Mutex<Metric::CompilerMetric>>,

	/// Monotonic clock for per-file phase timing.
	pub Clock: Arc<dyn Hosted::Time::Clock::Clock>,
}

use std::sync::{Arc, Mutex};

use crate::Configuration;
