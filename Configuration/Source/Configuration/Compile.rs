//! # Configuration::Compile: what the `compile` verb asks for
//!
//! ## Contract
//!
//! - `Struct`: the selected compilation roots (`Entry`, split on `Separator`),
//!   the suffix a file must carry (`Pattern`), the path fragments the walk
//!   skips (`Exclude`), the typed compiler options (`Config`) and the output
//!   directory (`Output`).
//! - `Struct::Fn(Entry, Exclude, Output) -> Self`: Rest's own request - the
//!   host's separator and the `.ts` suffix, with only roots, exclusions and
//!   output taken from the caller.
//! - `MUST` carry the compiler options whole: `Config` is a `Compiler::Struct`
//!   field, not a second set of flags (mechanism: field type).
//! - `MUST` use the host's separator: `Default` sets `Separator` to
//!   `std::path::MAIN_SEPARATOR`, because the roots were composed with
//!   `Path::join`.
//!
//! ## Limits
//!
//! - The struct does not discover a root; `Entry` is passed in by the caller.
//! - `Exclude` fragments are matched as substrings of the slash-normalised full
//!   path, the same rule `CLI::Walk` uses.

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
}

impl Struct {
	/// The request Rest itself makes when it compiles a tree's TypeScript.
	///
	/// Two facts are identical at every call site and were written out twice:
	/// the separator (the host's, because the roots were composed with
	/// `Path::join`) and the suffix (`".ts"`, which the walker matches with
	/// `ends_with`). Only the roots, the exclusions and the output differ
	/// between callers, so only those are taken.
	///
	/// The separator is not the `/` this struct defaults to: on a host whose
	/// separator is not `/`, a root composed by `Path::join` and split on `/`
	/// would split in the wrong place.
	pub fn Fn(
		Entry:Vec<Vec<String>>,

		Exclude:Vec<String>,

		Output:String,
	) -> Self {
		// Rest's own request differs from the default in three fields.
		// Spreading the default rather than restating it means the two cannot
		// drift, and a caller reading this can see what Rest decides.
		Self { Entry, Exclude, Output, ..Self::default() }
	}
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			Config:Compiler::Struct::default(),

			Entry:vec![],

			Exclude:vec![],

			Output:"out".to_string(),

			// A suffix, not a glob: the walker tests `path.ends_with(Pattern)`.
			// The glob spelling that stood here matched no path at all, so a
			// caller taking these defaults compiled nothing and was told it
			// succeeded.
			Pattern:".ts".to_string(),

			// The host's separator, not `/`: the roots are composed with
			// `Path::join`, so splitting them on `/` splits in the wrong place
			// wherever the host's separator is not `/`.
			Separator:std::path::MAIN_SEPARATOR,
		}
	}
}
