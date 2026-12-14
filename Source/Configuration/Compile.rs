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

impl Struct {
	/// The request Rest itself makes when it compiles a tree's TypeScript.
	///
	/// Three facts are identical at every call site and were written out twice:
	/// the separator (the host's, because the roots were composed with
	/// `Path::join`), the suffix (`".ts"`, which the walker matches with
	/// `ends_with`), and `UseDefineForClassFields: false` (VS Code's class-field
	/// form). Only the roots, the exclusions and the output differ between
	/// callers, so only those are taken.
	///
	/// The separator is not the `/` this struct defaults to: on a host whose
	/// separator is not `/`, a root composed by `Path::join` and split on `/`
	/// would split in the wrong place.
	pub fn Fn(Entry:Vec<Vec<String>>, Exclude:Vec<String>, Output:String) -> Self {
		// Rest's own request differs from the default in exactly three fields.
		// Spreading the default rather than restating it means the two cannot
		// drift, and a caller reading this can see what Rest decides.
		Self {
			Entry,

			Exclude,

			Output,
			..Self::default()
		}
	}
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			Entry:vec![],

			// The host's separator, not `/`: the roots are composed with
			// `Path::join`, so splitting them on `/` splits in the wrong place
			// wherever the host's separator is not `/`.
			Separator:std::path::MAIN_SEPARATOR,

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
