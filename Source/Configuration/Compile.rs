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

	/// Path fragments the walk skips.
	///
	/// The compile walk and the default walk had two different answers to
	/// "which files": this one read no exclusion at all, so a tree with a
	/// 100 MB test corpus compiled all of it while `--Exclude` sat in
	/// `--help` doing nothing. The fragments are matched as substrings of the
	/// full path, the same rule `CLI::Walk` uses.
	pub Exclude:Vec<String>,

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

			// A suffix, not a glob: the walker tests `path.ends_with(Pattern)`.
			// The glob spelling that stood here matched no path at all, so a
			// caller taking these defaults compiled nothing and was told it
			// succeeded.
			Pattern:".ts".to_string(),

			Exclude:vec![],

			Config:Compiler::Struct::default(),

			Output:"out".to_string(),

			// VS Code compatibility: false keeps the assignment form for
			// class fields.
			UseDefineForClassFields:false,
		}
	}
}
