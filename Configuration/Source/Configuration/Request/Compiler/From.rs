//! # Configuration::Request::Compiler::From: options from pinned declarations
//!
//! ## Contract
//!
//! - `From(&Declared) -> Self`: builds the options from the pinned upstream
//!   declarations, keeping the `Default` value for each setting the declaration
//!   does not state.
//! - `MUST` derive `ModuleFormat` from the `Module` spelling, never leave it at
//!   a default that disagrees with it (mechanism: `ModuleFormat::Parse`).
//! - Refuses a free-form module format:
//!   `ModuleFormat::ConfigurationModuleFormat` is the only accepted type, and
//!   an unknown string parses to CommonJS (mechanism: `match`).
//!
//! ## Limits
//!
//! - AMD and UMD parse to their own variants and are refused later by the
//!   transformer, not here.

impl RequestCompilerRow {
	/// Build the compiler options from the pinned upstream declarations.
	///
	/// The standalone `Default` stays: a `Rest` invocation outside a Land
	/// construction has no upstream to inherit from. A construction does, and
	/// this is how it says so - the value comes from the source, not from this
	/// module's opinion.
	pub fn From(Declared: &Declared) -> Self {
		let mut Each = Self::default();

		match &Declared.Target {
			Some(Target) => {
				Each.Target = Target.to_lowercase();
			},

			None => {},
		}

		match &Declared.Module {
			Some(Module) => {
				Each.Module = Module.to_lowercase();
			},

			None => {},
		}

		// The format is derived from the module spelling, never left at a
		// default that disagrees with it.
		Each.ModuleFormat =
			ModuleFormat::ConfigurationModuleFormat::Parse(&Each.Module);

		match &Declared.ExperimentalDecorators {
			Some(Enabled) => {
				Each.ExperimentalDecorators = *Enabled;
			},

			None => {},
		}

		match &Declared.UseDefineForClassFields {
			Some(Enabled) => {
				Each.UseDefineForClassFields = *Enabled;
			},

			None => {},
		}

		Each.JSX = RequestCompilerRow::JSX_Declared(Declared.JSX.as_deref());

		match &Declared.SourceMap {
			Some(Enabled) => {
				Each.SourceMap = *Enabled;
			},

			None => {},
		}

		// `removeComments: false` means comments are kept.
		match &Declared.RemoveComments {
			Some(Removed) => {
				Each.Comments = !Removed;
			},

			None => {},
		}

		Each
	}
}

use crate::Configuration::{
	ModuleFormat,
	Request::Effective::Model::Declared::ModelDeclaredRow as Declared,
};
use super::RequestCompilerRow;
