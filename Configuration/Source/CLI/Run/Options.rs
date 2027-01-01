//! # CLI::Run::Options: the typed compiler options
//!
//! ## Contract
//!
//! - `Fn(Target: &str, Module: &str, SourceMaps: bool, UseDefineForClassFields:
//!   bool, JSX: bool, Minify: bool, Mangle: bool, StripComments: bool,
//!   Generated: bool) -> Configuration::Request::Compiler::Struct`: builds the
//!   one compiler options value from the parsed `Compile` or `Watch` arguments,
//!   starting from `Configuration::Request::Compiler::Struct::default()` and
//!   overriding only what an argument decides.
//! - `MUST` take the defaults from the parser: `Target` and `Module` carry
//!   their clap defaults, so this function never substitutes a value.
//!
//! ## Limits
//!
//! - It reads only the options both verbs declare; other compiler options come
//!   from `Configuration::Request::Compiler::Struct::default()`.

/// The typed compiler options both verbs read from the same flags.
///
/// One constructor keeps `--Target` and `--Module` from being honoured by one
/// verb and dropped by the other.
pub(crate) fn Fn(
	Target: &str,

	Module: &str,

	SourceMaps: bool,

	UseDefineForClassFields: bool,

	JSX: bool,

	Minify: bool,

	Mangle: bool,

	StripComments: bool,

	Generated: bool,
) -> Configuration::Request::Compiler::RequestCompilerRow {
	// One authority: start from the default and override only what a flag
	// decides. Building the whole struct here meant a change to
	// `Configuration::Request::Compiler::Struct::default` reached nothing a
	// real `Compile` invocation reads - `EmitDecoratorsMetadata` was edited
	// twice in that default and measured as having no effect at all.
	let mut Config =
		Configuration::Request::Compiler::RequestCompilerRow::default();

	Config.Target = Target.to_string();

	Config.Module = Module.to_string();

	Config.ModuleFormat =
		Configuration::ModuleFormat::ConfigurationModuleFormat::Parse(Module);

	// Both verbs (`Compile` and `Watch`) declare the flag, so a watched
	// rebuild emits the same artefacts as the build it follows.
	Config.SourceMap = SourceMaps;

	Config.UseDefineForClassFields = UseDefineForClassFields;

	Config.JSX = JSX;

	Config.Minify = Minify;

	Config.Mangle = Mangle;

	if StripComments {
		Config.Comments = false;
	}

	Config.Generated = Generated;

	Config
}

use crate::Configuration;
