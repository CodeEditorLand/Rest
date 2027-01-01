//! # Configuration::Stage::Bundle::Compiler: the compiler options for a bundle
//!
//! ## Contract
//!
//! - `Compiler(&self) -> Compiler::RequestCompilerRow`: the compiler options a
//!   bundled file is compiled under, with `Module` and `ModuleFormat` derived
//!   from `Format`.
//! - `MUST` fix `Comments: false`, `EmitDecoratorsMetadata: true`,
//!   `ExperimentalDecorators: true` and `UseDefineForClassFields: false`
//!   regardless of the fields on this struct.
//!
//! ## Limits
//!
//! - `Format` is a free string; an unknown spelling parses to CommonJS.

impl StageBundleRow {
	/// The compiler options a bundled file is compiled under.
	pub fn Compiler(&self) -> Compiler::RequestCompilerRow {
		Compiler::RequestCompilerRow {
			Comments:false,

			EmitDecoratorsMetadata:true,

			ExperimentalDecorators:true,

			Generated:false,

			JSX:false,

			Minify:self.Minify,

			Mangle:false,

			Module:self.Format.clone(),

			ModuleFormat:crate::Configuration::ModuleFormat::ConfigurationModuleFormat::Parse(
				&self.Format,
			),

			SourceMap:self.SourceMap,

			Target:self.Target.clone(),

			UseDefineForClassFields:false,
		}
	}
}

use crate::Configuration::Request::Compiler;
use super::StageBundleRow;
