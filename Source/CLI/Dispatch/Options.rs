//! # CLI::Dispatch::Options: the typed compiler options
//!
//! ## What this is
//!
//! Builds the one `Configuration::Compiler::Struct` both verbs read from the
//! same flags.
//!
//! ## Why it exists
//!
//! A watched rebuild must produce what the build it follows would produce, so
//! the two verbs cannot disagree about `--target` or `--module`. One
//! constructor means a flag cannot be honoured by one verb and dropped by the
//! other.
//!
//! ## What it refuses
//!
//! - A default that is not the surface's default: the fallbacks here match the
//!   clap defaults, so a missing flag means the same thing in both places.

use clap::ArgMatches;

use crate::Configuration;

/// The typed compiler options both verbs read from the same flags.
///
/// ## Why it exists
///
/// A watched rebuild must produce what the build it follows would produce, so
/// the two verbs cannot disagree about `--target` or `--module`. One
/// constructor means a flag cannot be honoured by one verb and dropped by the
/// other.
pub(crate) fn Fn(Matches:&ArgMatches) -> Configuration::Compiler::Struct {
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

		// TypeScript emits no decorator metadata unless asked, and VS Code's
		// pinned `tsconfig.base.json` does not ask. Emitting it adds a helper
		// import per decorated file for a value nothing reads.
		EmitDecoratorsMetadata:false,

		TreeShaking:true,

		Minify:false,

		ModuleFormat:Configuration::ModuleFormat::Enum::Parse(&Module),
	}
}
