//! # CLI::Dispatch::Options: the typed compiler options
//!
//! ## Contract
//!
//! - `Fn(&ArgMatches) -> Configuration::Compiler::Struct`: builds the one
//!   compiler options value from the `Target`, `Module`, `SourceMaps` and
//!   `UseDefineForClassFields` flags, starting from
//!   `Configuration::Compiler::Struct::default()` and overriding only what a
//!   flag decides.
//! - `MUST` match the clap defaults: `Target` falls back to `esnext` and
//!   `Module` to `esmodule` when absent (mechanism: `Or` fallback).
//!
//! ## Limits
//!
//! - It reads only the flags both verbs declare; other compiler options come
//!   from `Configuration::Compiler::Struct::default()`.

use clap::ArgMatches;

use crate::Configuration;

/// The typed compiler options both verbs read from the same flags.
///
/// One constructor keeps `--target` and `--module` from being honoured by one
/// verb and dropped by the other.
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
