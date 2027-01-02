//! # Compiler::Stage::Compile: one file from source text to JavaScript
//!
//! ## Contract
//!
//! - `Compile(&self, <FilePath>, <Input>, <Output>) -> Result<String>`: parses,
//!   transforms, generates and emits one source in a single scope, writes the
//!   output and map, records `Count`/`Elapsed`/`Waiting`, and returns the lossy
//!   output path (`anyhow::Result<String>`).
//! - Under `RestReactorBuild`, `CompileRebased(&self, <FilePath>, <Input>,
//!   <Output>, <Rebase>) -> Result<String>` does the same with relative
//!   specifiers that escape the rebase root rewritten on the single parsed AST,
//!   before transform and codegen.
//! - `MUST NOT` let the AST outlive its allocator: parse, transform and
//!   generate share one scope (mechanism: `Parse::Compile` owns the
//!   `Allocator`).
//! - Under `Generated`, stamps the provenance banner and writes the retitled
//!   JSDoc module header derived from the source module header below it.
//! - Refuses a stage failure: parse, transform, codegen or write errors return
//!   an `anyhow` error naming the stage (mechanism: `Result`/`?`).
//!
//! ## Limits
//!
//! - `Metric.Error` is incremented for a failed compile; `Count`, `Elapsed` and
//!   `Waiting` are updated only for a successful one.
//! - A poisoned metric mutex is recovered through `Hosted::Poison::Recover::Fn`
//!   rather than turning one panic into a cascading lock panic.

impl RestCompiler {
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
	pub fn Compile(
		&self,

		FilePath: &str,

		Input: String,

		Output: &Path,
	) -> anyhow::Result<String> {
		self.Run(FilePath, Input, Output, None)
	}

	/// Compile one source text into the given output path, rewriting relative
	/// specifiers that escape the rebase root on the single parsed AST.
	///
	/// # Errors
	///
	/// Returns an error when parsing, transforming, code generation or writing
	/// the output or map fails.
	#[cfg(feature = "RestReactorBuild")]
	pub fn CompileRebased(
		&self,

		FilePath: &str,

		Input: String,

		Output: &Path,

		Rebase: &Rebase::Context::RebaseContextRow<'_>,
	) -> anyhow::Result<String> {
		self.Run(FilePath, Input, Output, Some(Rebase))
	}

	/// The one compile body both entry points share.
	fn Run(
		&self,

		FilePath: &str,

		Input: String,

		Output: &Path,

		Rebase: Option<&Rebase::Context::RebaseContextRow<'_>>,
	) -> anyhow::Result<String> {
	let Begin = self.Clock.Uptime();

	// The generated JSDoc module header is read from the source text before the
	// emitter formats the output; a source without a module header keeps the
	// plain provenance banner.
	let Header = match self.Config.Generated {
		true => Header::Fn(&Input),

		false => None,
	};

	// The body lives in one closure so a failed parse, transform, emit,
	// format or write reaches the single `Error` counter below instead of
	// returning past it.
		let Result = (|| -> anyhow::Result<String> {
			let Emitted = {
				let Parser =
					Configuration::Stage::Parse::StageParse::Fn(&self.Config);

				let Options =
					Configuration::Stage::Transform::StageTransform::Fn(
						&self.Config,
					);

				let Generator =
					Configuration::Stage::Generate::StageGenerateRowType::Fn(
						&self.Config,
					);

				// Parse, transform and generate in one scope. The AST never
				// outlives the allocator it borrows, so no lifetime has to be
				// extended and no `unsafe` is needed to say so.
				#[cfg(feature = "RestReactorBuild")]
				let Generated = match Rebase {
					Some(Rebase) => {
						Parse::CompileRebased(
							&Input, FilePath, &Parser, &Options, Output,
							&Generator, Rebase,
						)?
					},

					None => {
						Parse::Compile(
							&Input, FilePath, &Parser, &Options, Output,
							&Generator,
						)?
					},
				};

				#[cfg(not(feature = "RestReactorBuild"))]
				let Generated = Parse::Compile(
					&Input, FilePath, &Parser, &Options, Output, &Generator,
				)?;

				Emit::Fn::Fn(Generated.Code, Generated.Map, Output)
			};

			let Emitted = match self.Config.Generated {
				true => Formatted::Fn(Emitted, Output, Header.as_deref())?,

				false => Emitted,
			};

			Write::Fn(Output, &Emitted.Code, &Emitted.Map)?;

			{
				// The wait is measured, not assumed: the counter is shared by
				// every worker, and a build that spends its time queueing here
				// looks exactly like a build whose files got slower.
				let LockStarted = self.Clock.Uptime();

				let mut Totals = self
					.Metric
					.lock()
					.unwrap_or_else(Hosted::Poison::Recover::Fn);

				let Locked = self.Clock.Uptime();

				let Waited = Locked.saturating_sub(LockStarted);

				Totals.Count += 1;

				Totals.Elapsed += Locked.saturating_sub(Begin);

				Totals.Waiting += Waited;
			}

			Ok(R!(Output |> Lossy))
		})();

		if Result.is_err() {
			self.Metric
				.lock()
				.unwrap_or_else(Hosted::Poison::Recover::Fn)
				.Error += 1;
		}

		Result
	}
}

#[cfg(test)]
mod Tests;

use std::path::Path;

use Hosted::Time::Clock::Clock as _;

use crate::{Compiler::Lifecycle::Run::Rebase, Configuration};
use super::{
	super::{
		Output::{Emit, Write},
		RestCompiler,
	},
	Format::{Formatted, Header},
	Parse,
};
