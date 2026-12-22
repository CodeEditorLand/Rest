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
//!   generate share one scope (mechanism: `Parse::Compile` owns the
//!   `Allocator`).
//! - Refuses a stage failure: parse, transform, codegen or write errors return
//!   an `anyhow` error naming the stage (mechanism: `Result`/`?`).
//!
//! ## Limits
//!
//! - `Metric.Error` is not incremented; failed compiles return before totals
//!   are updated.
//! - Lock poisoning panics at `self.Metric.lock().unwrap()`.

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
	///
	/// # Errors
	///
	/// Returns an error when parsing, transforming, code generation or writing
	/// the output or map fails.
	///
	/// # Panics
	///
	/// Panics when the shared metric mutex is poisoned.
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

		let Emitted = match self.Config.Generated {
			true => Formatted(Emitted, Output)?,

			false => Emitted,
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

		Ok(R!(Output |> Lossy))
	}
}

/// Format one generated module and stamp its provenance.
///
/// The canonical rules are the same ones `dum Format` applies to authored
/// TypeScript, so the emitter produces the formatted bytes directly and the
/// generated-file fence skips the module afterwards.
///
/// # Errors
///
/// Returns an error when the generated module also requested a source map:
/// the inserted blank lines and banner shift every mapping, so that pair is
/// refused rather than written stale.
fn Formatted(
	mut Emitted:Emit::Struct,

	Output:&Path,
) -> anyhow::Result<Emit::Struct> {

	if Emitted.Map.is_some() {
		return Err(anyhow::anyhow!(
			"generated output cannot carry a source map: {}",

			Output.display()
		));
	}

	let Code = Style::LineEnding::Normalise(&Emitted.Code);

	let Code = Style::Blank::TypeScript::Transform(&Code);

	let Code = Style::Keys::Transform_TypeScript(&Code, Output);

	Emitted.Code = Stamp(Code, "Rest");

	Ok(Emitted)
}

/// Put the provenance banner above the module, after a shebang when present.
fn Stamp(Code:String, Producer:&str) -> String {

	let Banner = Hosted::Provenance::Line(Producer);

	match Code.starts_with("#!") {
		true => {
			match Code.find('\n') {
				Some(Index) => {
					format!(
						"{}\n{Banner}\n{}",

						&Code[..Index],

						&Code[Index + 1..]
					)
				},

				None => format!("{Code}\n{Banner}\n"),
			}
		},

		false => format!("{Banner}\n{Code}"),
	}
}
