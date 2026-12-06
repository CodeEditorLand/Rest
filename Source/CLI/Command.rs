//! # CLI::Command: the one clap surface
//!
//! ## What this is
//!
//! The complete argument surface: the `compile` subcommand with its input,
//! output, target, module, source-map, class-field, parallel and exclude
//! flags, plus the walk flags the default path reads.
//!
//! ## Why it exists
//!
//! Parsing happens once, here, so the dispatcher cannot re-parse the
//! process arguments and two readers cannot disagree about what was asked.
//!
//! ## What it refuses
//!
//! - `rename_all`: every long flag is written explicitly, because the
//!   external spellings (`--input`, `--output`, `--target`, `--module`)
//!   are a contract with `run_tests.sh` and the Output plugin.
//! - A second parse: `Fn` returns the matches, it never acts on them.
//! - A default subcommand: the absence of a verb is the walk, and that
//!   branch is explicit in `Dispatch`.

use clap::{Argument, ArgAction::SetTrue, ArgMatches, Command};

/// Parse the process arguments once.
pub fn Fn() -> ArgMatches {
	Command::new("Rest")
		.version(env!("CARGO_PKG_VERSION"))
		.author("Source 🖋️ Open 👐🏻 <Source/Open@editor.land>")
		.about("Rest ⛱️")
		.subcommand(
			Command::new("compile")
				.about("Compile TypeScript sources with OXC")
				.arg(
					Argument::new("Input")
						.short('i')
						.long("input")
						.value_name("INPUT")
						.required(true)
						.help("Input directory containing TypeScript files"),
				)
				.arg(
					Argument::new("Output")
						.short('o')
						.long("output")
						.value_name("OUTPUT")
						.required(true)
						.help("Output directory for compiled JavaScript files"),
				)
				.arg(
					Argument::new("Target")
						.long("target")
						.value_name("TARGET")
						.required(false)
						.default_value("es2024")
						.help("ECMAScript target (for example es2024)"),
				)
				.arg(
					Argument::new("Module")
						.long("module")
						.value_name("MODULE")
						.required(false)
						.default_value("esmodule")
						.help("Module system (commonjs, esmodule)"),
				)
				.arg(
					Argument::new("SourceMaps")
						.long("source-maps")
						.action(SetTrue)
						.required(false)
						.help("Enable source maps"),
				)
				.arg(
					Argument::new("UseDefineForClassFields")
						.long("use-define-for-class-fields")
						.action(SetTrue)
						.required(false)
						.help("Use defineForClassFields (VS Code: false)"),
				)
				.arg(
					Argument::new("Parallel")
						.short('P')
						.long("Parallel")
						.action(SetTrue)
						.required(false)
						.help("Parallel compilation ⏩"),
				)
				.arg(
					Argument::new("Exclude")
						.short('E')
						.long("Exclude")
						.value_name("EXCLUDE")
						.required(false)
						.default_value("node_modules,.d.ts")
						.help("Exclude patterns (comma-separated)"),
				),
		)
		.arg(
			Argument::new("Exclude")
				.short('E')
				.long("Exclude")
				.value_name("EXCLUDE")
				.required(false)
				.default_value("node_modules")
				.help("Exclude 🚫"),
		)
		.arg(
			Argument::new("Parallel")
				.short('P')
				.long("Parallel")
				.action(SetTrue)
				.required(false)
				.help("Parallel ⏩"),
		)
		.arg(
			Argument::new("Pattern")
				.long("Pattern")
				.value_name("PATTERN")
				.required(false)
				.default_value(".ts")
				.help("Pattern 🔍"),
		)
		.arg(
			Argument::new("Root")
				.short('R')
				.long("Root")
				.value_name("ROOT")
				.required(false)
				.default_value(".")
				.help("Root 📂"),
		)
		.get_matches()
}
