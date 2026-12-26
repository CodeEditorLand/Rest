//! # Compiler: one file from source text to JavaScript
//!
//! ## Contract
//!
//! - `Struct { Config, Metric }`: the typed options and the shared running
//!   totals.
//! - `Struct::Fn(Config) -> Struct`: builds a compiler with zeroed totals.
//! - `Compile(&self, <FilePath>, <Input>, <Output>) -> Result<String>`: parses,
//!   transforms, generates and emits one source in a single scope, writes the
//!   output and map, records `Count`/`Elapsed`/`Waiting`, and returns the lossy
//!   output path (`anyhow::Result<String>`).
//! - `MUST NOT` let the AST outlive its allocator: parse, transform and
//!   generate share one scope (mechanism: `Stage::Parse::Compile` owns the
//!   `Allocator`).
//! - Refuses a stage failure: parse, transform, codegen or write errors return
//!   an `anyhow` error naming the stage (mechanism: `Result`/`?`).
//!
//! ## Limits
//!
//! - `Metric.Error` is not incremented; failed compiles return before totals
//!   are updated.
//! - Lock poisoning panics at `self.Metric.lock().unwrap()`.

/// The build script's content-addressed compile cache, for library tests.
pub mod BuildCache;

pub mod Lifecycle;

pub mod Metric;

pub mod Output;

pub mod Stage;

/// The OXC compiler: options, totals, and the compile run.
pub struct Struct {
	/// The typed options every file is compiled under.
	pub Config:Configuration::Request::Compiler::Struct,

	/// The running totals a build reports.
	pub Metric:Arc<Mutex<Metric::Struct>>,
}

use std::sync::{Arc, Mutex};

use crate::Configuration;
