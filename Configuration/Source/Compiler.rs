//! # Compiler: one file from source text to JavaScript
//!
//! ## What this is
//!
//! The OXC compiler itself: the typed options, the running totals, and the
//! one method that takes a file's text to its output path through parse,
//! transform and generate.
//!
//! ## Why it exists
//!
//! The three stages share an allocator. Keeping them in one method means
//! the allocator and the AST it owns are dropped together at the end of one
//! block, before the next file is parsed, which is the invariant the
//! original segfault broke. One parse per revision is also the plan's
//! requirement, and it can only be stated where all three stages meet.
//!
//! ## What it refuses
//!
//! - A second parse: one call parses, transforms and generates, so the AST is
//!   never re-parsed and never outlives its allocator.
//! - A dangling AST: `Parse::Compile` owns the allocator for the whole
//!   sequence, so there is no lifetime to extend and no `unsafe` in the path.
//! - A silent stage failure: a parse, transform or codegen error becomes an
//!   `anyhow` error naming the stage.

use std::{
	path::Path,
	sync::{Arc, Mutex},
	time::Instant,
};

use crate::Configuration;

pub mod Emit;

pub mod Generate;

pub mod Metric;

pub mod Parse;

pub mod Run;

pub mod Transform;

pub mod Watch;

pub mod Write;

/// The OXC compiler: options, totals, and the compile run.
pub struct Struct {
	/// The typed options every file is compiled under.
	pub Config:Configuration::Compiler::Struct,

	/// The running totals a build reports.
	pub Metric:Arc<Mutex<Metric::Struct>>,
}

impl Struct {
	/// Create a compiler with the given options.
	pub fn Fn(Config:Configuration::Compiler::Struct) -> Self {
		Self { Config, Metric:Arc::new(Mutex::new(Metric::Struct::default())) }
	}

	/// Compile one source text into the given output path.
	///
	/// The parse, the transform and the code generation happen in one
	/// block so the allocator and the AST are dropped together before the
	/// next file is read.
	pub fn Compile(
		&self,

		FilePath:&str,

		Input:String,

		Output:&Path,
	) -> anyhow::Result<String> {
		let Begin = Instant::now();

		let Emitted = {
			let Parser = Configuration::Parse::Struct::Fn(&self.Config);

			let Options = Configuration::Transform::Struct::Fn(&self.Config);

			let Generator = Configuration::Generate::Struct::Fn(&self.Config);

			// Parse, transform and generate in one scope. The AST never
			// outlives the allocator it borrows, so no lifetime has to be
			// extended and no `unsafe` is needed to say so.
			let Generated = Parse::Compile(
				&Input, FilePath, &Parser, &Options, Output, &Generator,
			)?;

			Emit::Fn(Generated.Code, Generated.Map, Output)
		};

		Write::Fn(Output, &Emitted.Code, &Emitted.Map)?;

		{
			// The wait is measured, not assumed: the counter is shared by every
			// worker, and a build that spends its time queueing here looks
			// exactly like a build whose files got slower.
			let LockStarted = std::time::Instant::now();

			let mut Totals = self.Metric.lock().unwrap();

			let Waited = LockStarted.elapsed();

			Totals.Count += 1;

			Totals.Elapsed += Begin.elapsed();

			Totals.Waiting += Waited;
		}

		Ok(Output.to_string_lossy().to_string())
	}
}
