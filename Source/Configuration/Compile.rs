//! # Configuration::Compile: what the `compile` verb asks for
//!
//! ## What this is
//!
//! The selected compilation root, the suffix a file must carry, the output
//! directory, the compiler options and the one VS Code compatibility flag.
//!
//! ## Why it exists
//!
//! `Compiler::Run::Fn` and `Compiler::Watch::Fn` take the same value, so a
//! one-shot build and a watched rebuild cannot disagree about the root, the
//! pattern or the output directory.
//!
//! ## What it refuses
//!
//! - An implicit root: `Entry` is the selected root, passed in, never
//!   discovered here.
//! - A defaulted target: the compiler options are owned by
//!   `Configuration::Compiler::Struct`, and this struct carries them whole.
//! - A second output field: `Output` is the only destination.

use crate::Configuration::Compiler;

/// The compilation request: roots, pattern, options and output.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The selected compilation roots, component by component.
	pub Entry:Vec<Vec<String>>,

	/// The separator the roots are split on.
	pub Separator:char,

	/// The suffix a file must carry to be compiled.
	pub Pattern:String,

	/// The typed compiler options.
	pub Config:Compiler::Struct,

	/// The directory the compiled files are written to.
	pub Output:String,

	/// Use `defineForClassFields` (VS Code: false).
	pub UseDefineForClassFields:bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			Entry:vec![],

			Separator:'/',

			Pattern:"**/*.ts".to_string(),

			Config:Compiler::Struct::default(),

			Output:"out".to_string(),

			// VS Code compatibility: false keeps the assignment form for
			// class fields.
			UseDefineForClassFields:false,
		}
	}
}
