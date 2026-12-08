//! # CLI::Dispatch: the one dispatcher
//!
//! ## What this is
//!
//! The branch every invocation takes: the `compile` verb builds the typed
//! options and hands them to `Compiler::Run::Fn`; the `watch` verb hands the
//! same options to `Compiler::Watch::Fn`; the absence of a verb walks the tree
//! and builds each entry.
//!
//! ## Why it exists
//!
//! The parser and the verbs live in one crate, so the dispatcher is the only
//! place that can see both. Putting the branch here means a new verb is one
//! arm, not a second entry point. `Fn` reads the process arguments and `Match`
//! dispatches them, so a probe can dispatch an argument vector without a
//! process to read.
//!
//! ## What it refuses
//!
//! - A second parse: `Command::Fn` is called once and its matches flow down.
//! - A second dispatcher: `Match` is the only branch over the verbs, and `Fn`
//!   is the only place that reads the process arguments.
//! - A silent fallback: a missing required value is a panic with a named
//!   message, and a failed compile returns the error to `main`.
//! - A flag one verb honours and the other drops: both verbs build their
//!   options through `CompilerOptions`, so `--target` and `--module` cannot
//!   mean two things.

use std::path::PathBuf;

use clap::ArgMatches;

use crate::{
	CLI::{Command, Entry, Options, Parallel, Sequential},
	Compiler,
	Configuration,
};

/// The typed compiler options both verbs read from the same flags.
///
/// ## Why it exists
///
/// A watched rebuild must produce what the build it follows would produce, so
/// the two verbs cannot disagree about `--target` or `--module`. One
/// constructor means a flag cannot be honoured by one verb and dropped by the
/// other.
fn CompilerOptions(Matches:&ArgMatches) -> Configuration::Compiler::Struct {
	let Target = Matches
		.get_one::<String>("Target")
		.cloned()
		.unwrap_or_else(|| "es2024".to_string());

	let Module = Matches
		.get_one::<String>("Module")
		.cloned()
		.unwrap_or_else(|| "esmodule".to_string());

	Configuration::Compiler::Struct {
		Target,

		Module:Module.clone(),

		Strict:true,

		EmitDecoratorsMetadata:true,

		TreeShaking:true,

		Minify:false,

		ModuleFormat:Configuration::ModuleFormat::Enum::Parse(&Module),
	}
}

/// Run the verb the process asked for.
pub async fn Fn() -> anyhow::Result<()> { Match(Command::Fn()).await }

/// Dispatch one already-parsed command surface.
pub async fn Match(Matches:ArgMatches) -> anyhow::Result<()> {
	match (
		Matches.subcommand_matches("compile"),
		Matches.subcommand_matches("watch"),
	) {
		(Some(Compile), _) => {
			let Input = Compile
				.get_one::<String>("Input")
				.expect("Cannot get Input.")
				.to_owned();

			let Output = Compile
				.get_one::<String>("Output")
				.expect("Cannot get Output.")
				.to_owned();

			let Parallel = Compile.get_flag("Parallel");

			let UseDefineForClassFields =
				Compile.get_flag("UseDefineForClassFields");

			Compiler::Run::Fn(
				Configuration::Compile::Struct {
					Entry:vec![vec![Input]],

					Separator:std::path::MAIN_SEPARATOR,

					Pattern:".ts".to_string(),

					Config:CompilerOptions(Compile),

					Output,

					UseDefineForClassFields,
				},
				Parallel,
			)
			.await
		},

		(None, Some(Watch)) => {
			let Input = Watch
				.get_one::<String>("Input")
				.expect("Cannot get Input.")
				.to_owned();

			let Output = Watch
				.get_one::<String>("Output")
				.expect("Cannot get Output.")
				.to_owned();

			let UseDefineForClassFields =
				Watch.get_flag("UseDefineForClassFields");

			// The watched root is the input directory: every write under it
			// is a candidate for a rebuild.
			Compiler::Watch::Fn(
				PathBuf::from(&Input),
				Configuration::Compile::Struct {
					Entry:vec![vec![Input]],

					Separator:std::path::MAIN_SEPARATOR,

					Pattern:".ts".to_string(),

					Config:CompilerOptions(Watch),

					Output,

					UseDefineForClassFields,
				},
			)
			.await
		},

		(None, None) => {
			let Options = Options::Struct::Fn(&Matches);

			let Entry = Entry::Struct::Fn(&Options);

			match Entry.Parallel {
				true => {
					Parallel::Fn(Entry).await;
				},

				false => {
					Sequential::Fn(Entry).await;
				},
			}

			Ok(())
		},
	}
}
