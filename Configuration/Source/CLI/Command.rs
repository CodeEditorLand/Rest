//! # CLI::Command: the one clap parse
//!
//! ## Contract
//!
//! - `Fn() -> ArgMatches`: parses the process arguments once against
//!   `Surface::Fn`'s command surface and returns the matches without acting on
//!   them.
//! - `MUST NOT` parse the process arguments anywhere else; the dispatcher
//!   receives the matches (mechanism: single `Fn` returning `ArgMatches`).
//! - Refuses an invalid invocation through clap's error exit (mechanism: clap's
//!   `get_matches`).
//!
//! ## Limits
//!
//! - It does not select a default subcommand: the absence of a verb is the
//!   walk, decided in `CLI::Dispatch::Match`.

use clap::ArgMatches;

pub mod Surface {
	//! # CLI::Command::Surface: the clap surface
	//!
	//! ## Contract
	//!
	//! - `Fn() -> Command`: the complete clap surface - the `compile` and
	//!   `watch` subcommands with their flags, `land`, `reach`, `explore`,
	//!   `model`, `facts`, `server` and `artifact`, plus the walk flags
	//!   (`--Exclude`, `--Parallel`, `--Pattern`, `--Root`).
	//! - `MUST` write every long flag explicitly, keeping the external
	//!   spellings (`--input`, `--output`, `--target`, `--module`).
	//! - `MUST NOT` declare a flag the watched rebuild cannot honour: `watch`
	//!   carries no `--Parallel` and no `--Exclude`.
	//!
	//! ## Limits
	//!
	//! - It builds the command definition only; it reads no arguments.

	use clap::{Arg, ArgAction::SetTrue, Command};

	/// The command surface itself, before it reads any arguments.
	///
	/// Returning the surface lets a probe parse an argument vector and ask
	/// whether a verb is named in `--help` and reaches the dispatcher.
	pub fn Fn() -> Command {
		Command::new("Rest")
			.version(env!("CARGO_PKG_VERSION"))
			.author("Source 🖋️ Open 👐🏻 <Source/Open@editor.land>")
			.about("Rest ⛱️")
			.subcommand(
				Command::new("compile")
					.about("Compile TypeScript sources with OXC")
					.arg(
						Arg::new("Input")
							.short('i')
							.long("input")
							.value_name("INPUT")
							.required(true)
							.help(
								"Input directory containing TypeScript files",
							),
					)
					.arg(
						Arg::new("Output")
							.short('o')
							.long("output")
							.value_name("OUTPUT")
							.required(true)
							.help(
								"Output directory for compiled JavaScript \
								 files",
							),
					)
					.arg(
						Arg::new("Target")
							.long("target")
							.value_name("TARGET")
							.required(false)
							.default_value("esnext")
							.help("ECMAScript target (for example esnext)"),
					)
					.arg(
						Arg::new("Module")
							.long("module")
							.value_name("MODULE")
							.required(false)
							.default_value("esmodule")
							.help("Module system (commonjs, esmodule)"),
					)
					.arg(
						Arg::new("SourceMaps")
							.long("source-maps")
							.action(SetTrue)
							.required(false)
							.help("Enable source maps"),
					)
					.arg(
						Arg::new("UseDefineForClassFields")
							.long("use-define-for-class-fields")
							.action(SetTrue)
							.required(false)
							.help("Use defineForClassFields (VS Code: false)"),
					)
					.arg(
						Arg::new("Parallel")
							.short('P')
							.long("Parallel")
							.action(SetTrue)
							.required(false)
							.help("Parallel compilation ⏩"),
					)
					.arg(
						Arg::new("Exclude")
							.short('E')
							.long("Exclude")
							.value_name("EXCLUDE")
							.required(false)
							.default_value("node_modules,.d.ts")
							.help("Exclude patterns (comma-separated)"),
					),
			)
			.subcommand(
				Command::new("watch")
					.about("Recompile TypeScript sources as they are written")
					.arg(
						Arg::new("Input")
							.short('i')
							.long("input")
							.value_name("INPUT")
							.required(true)
							.help("Directory to watch for TypeScript files"),
					)
					.arg(
						Arg::new("Output")
							.short('o')
							.long("output")
							.value_name("OUTPUT")
							.required(true)
							.help(
								"Output directory for compiled JavaScript \
								 files",
							),
					)
					.arg(
						Arg::new("Target")
							.long("target")
							.value_name("TARGET")
							.required(false)
							.default_value("esnext")
							.help("ECMAScript target (for example esnext)"),
					)
					.arg(
						Arg::new("Module")
							.long("module")
							.value_name("MODULE")
							.required(false)
							.default_value("esmodule")
							.help("Module system (commonjs, esmodule)"),
					)
					.arg(
						Arg::new("SourceMaps")
							.long("source-maps")
							.action(SetTrue)
							.required(false)
							.help("Enable source maps"),
					)
					.arg(
						Arg::new("UseDefineForClassFields")
							.long("use-define-for-class-fields")
							.action(SetTrue)
							.required(false)
							.help("Use defineForClassFields (VS Code: false)"),
					),
			)
			.subcommand(Command::new("land").about(
				"Compile Land's own Element TypeScript with this compiler",
			))
			.subcommand(
				Command::new("reach")
					.about("Report how much of the tree the entries reach"),
			)
			.subcommand(Command::new("explore").about(
				"Generative exploration of the pinned source: contexts, typed \
				 holes, reach, sequences",
			))
			.subcommand(Command::new("model").about(
				"Re-emit the Element's Model projections from the store (no \
				 tree rebuild)",
			))
			.subcommand(Command::new("facts").about(
				"Derive the source facts (state families, events) into the \
				 store (no tree rebuild)",
			))
			.subcommand(Command::new("server").about(
				"Compile the VS Code server tree and place what it runs with",
			))
			.subcommand(
				Command::new("artifact")
					.about(
						"Realise a declared candidate set (tree copies) from \
						 a JSON config",
					)
					.arg(
						Arg::new("config")
							.short('c')
							.long("config")
							.value_name("CONFIG")
							.required(false)
							.help(
								"JSON list of candidate objects (omit for the \
								 server tree)",
							),
					),
			)
			.arg(
				Arg::new("Exclude")
					.short('E')
					.long("Exclude")
					.value_name("EXCLUDE")
					.required(false)
					.default_value("node_modules")
					.help("Exclude 🚫"),
			)
			.arg(
				Arg::new("Parallel")
					.short('P')
					.long("Parallel")
					.action(SetTrue)
					.required(false)
					.help("Parallel ⏩"),
			)
			.arg(
				Arg::new("Pattern")
					.long("Pattern")
					.value_name("PATTERN")
					.required(false)
					.default_value(".ts")
					.help("Pattern 🔍"),
			)
			.arg(
				Arg::new("Root")
					.short('R')
					.long("Root")
					.value_name("ROOT")
					.required(false)
					.default_value(".")
					.help("Root 📂"),
			)
	}
}

/// Parse the process arguments once.
pub fn Fn() -> ArgMatches { Surface::Fn().get_matches() }
