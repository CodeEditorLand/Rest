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
	let Target = R!(Matches
		.get_one::<String>("Target")
		.cloned()
		|> Or("esnext".to_string()));

	let Module = R!(Matches
		.get_one::<String>("Module")
		.cloned()
		|> Or("esmodule".to_string()));

	// One authority: start from the default and override only what a flag
	// decides. Building the whole struct here meant a change to
	// `Configuration::Compiler::Struct::default` reached nothing a real
	// `compile` invocation reads - `EmitDecoratorsMetadata` was edited twice
	// in that default and measured as having no effect at all.
	let mut Config = Configuration::Compiler::Struct::default();

	Config.Target = Target;

	Config.Module = Module.clone();

	Config.ModuleFormat = Configuration::ModuleFormat::Enum::Parse(&Module);

	// Both verbs (`compile` and `watch`) declare the flag, so a watched
	// rebuild emits the same artefacts as the build it follows.
	Config.SourceMap = Matches.get_flag("SourceMaps");

	Config.UseDefineForClassFields =
		Matches.get_flag("UseDefineForClassFields");

	Config
}
