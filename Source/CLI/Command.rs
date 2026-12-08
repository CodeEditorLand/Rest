//! # CLI::Command: the one clap surface
//!
//! ## What this is
//!
//! The complete argument surface: the `compile` subcommand with its input,
//! output, target, module, source-map, class-field, parallel and exclude
//! flags, the `watch` subcommand with the flags a rebuild reads, plus the walk
//! flags the default path reads.
//!
//! ## Why it exists
//!
//! Parsing happens once, here, so the dispatcher cannot re-parse the
//! process arguments and two readers cannot disagree about what was asked.
//!
//! ## What it refuses
//!
//! - `rename_all`: every long flag is written explicitly, because the external
//!   spellings (`--input`, `--output`, `--target`, `--module`) are a contract
//!   with `run_tests.sh` and the Output plugin.
//! - A second parse: `Fn` returns the matches, it never acts on them.
//! - A default subcommand: the absence of a verb is the walk, and that branch
//!   is explicit in `Dispatch`.
//! - A flag the watched rebuild cannot honour: `watch` carries no `--Parallel`
//!   and no `--Exclude`, because the loop rebuilds one file at a time and does
//!   not filter paths. A flag that does nothing is a lie in `--help`.

use clap::{Arg, ArgAction::SetTrue, ArgMatches, Command};

/// Parse the process arguments once.
pub fn Fn() -> ArgMatches { Surface().get_matches() }

/// The command surface itself, before it reads any arguments.
///
/// ## Why it exists
///
/// `Fn` reads the process arguments, which a probe cannot supply. Returning
/// the surface lets a probe parse an argument vector and ask whether a verb is
/// named in `--help` and reaches the dispatcher.
pub fn Surface() -> Command {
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
						.help("Input directory containing TypeScript files"),
				)
				.arg(
					Arg::new("Output")
						.short('o')
						.long("output")
						.value_name("OUTPUT")
						.required(true)
						.help("Output directory for compiled JavaScript files"),
				)
				.arg(
					Arg::new("Target")
						.long("target")
						.value_name("TARGET")
						.required(false)
						.default_value("es2024")
						.help("ECMAScript target (for example es2024)"),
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
						.help("Output directory for compiled JavaScript files"),
				)
				.arg(
					Arg::new("Target")
						.long("target")
						.value_name("TARGET")
						.required(false)
						.default_value("es2024")
						.help("ECMAScript target (for example es2024)"),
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
					Arg::new("UseDefineForClassFields")
						.long("use-define-for-class-fields")
						.action(SetTrue)
						.required(false)
						.help("Use defineForClassFields (VS Code: false)"),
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
