//! # CLI::Dispatch: the one dispatcher
//!
//! ## What this is
//!
//! The branch every invocation takes: the `compile` verb builds the typed
//! options and hands them to `Compiler::Run::Fn`; the absence of a verb
//! walks the tree and builds each entry.
//!
//! ## Why it exists
//!
//! The parser and the verbs live in one crate, so the dispatcher is the
//! only place that can see both. Putting the branch here means a new verb
//! is one arm, not a second entry point.
//!
//! ## What it refuses
//!
//! - A second parse: `Command::Fn` is called once and its matches flow down.
//! - A silent fallback: a missing required value is a panic with a named
//!   message, and a failed compile returns the error to `main`.
//! - A second dispatcher beside this one.

use crate::{
	CLI::{Command, Entry, Options, Parallel, Sequential},
	Compiler,
	Configuration,
};

/// Run the verb the process asked for.
pub async fn Fn() -> anyhow::Result<()> {
	let Matches = Command::Fn();

	match Matches.subcommand_matches("compile") {
		Some(Compile) => {
			let Input = Compile
				.get_one::<String>("Input")
				.expect("Cannot get Input.")
				.to_owned();

			let Output = Compile
				.get_one::<String>("Output")
				.expect("Cannot get Output.")
				.to_owned();

			let Target = Compile
				.get_one::<String>("Target")
				.cloned()
				.unwrap_or_else(|| "es2024".to_string());

			let Module = Compile
				.get_one::<String>("Module")
				.cloned()
				.unwrap_or_else(|| "esmodule".to_string());

			let Parallel = Compile.get_flag("Parallel");

			let UseDefineForClassFields =
				Compile.get_flag("UseDefineForClassFields");

			let Config = Configuration::Compiler::Struct {
				Target,

				Module:Module.clone(),

				Strict:true,

				EmitDecoratorsMetadata:true,

				TreeShaking:true,

				Minify:false,

				ModuleFormat:Configuration::ModuleFormat::Enum::Parse(&Module),
			};

			Compiler::Run::Fn(
				Configuration::Compile::Struct {
					Entry:vec![vec![Input]],

					Separator:std::path::MAIN_SEPARATOR,

					Pattern:".ts".to_string(),

					Config,

					Output,

					UseDefineForClassFields,
				},
				Parallel,
			)
			.await
		},

		None => {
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
