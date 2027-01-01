//! # Configuration::Request::Compile: what the `compile` verb asks for
//!
//! ## Contract
//!
//! - `RequestCompileRow`: the selected compilation roots (`Entry`, split on
//!   `Separator`), the suffix a file must carry (`Pattern`), the path fragments
//!   the walk skips (`Exclude`), the typed compiler options (`Config`) and the
//!   output directory (`Output`).
//! - `Struct::Fn(Entry, Exclude, Output) -> Self`: Rest's own request - the
//!   host's separator and the `.ts` suffix, with only roots, exclusions and
//!   output taken from the caller.
//! - `MUST` carry the compiler options whole: `Config` is a
//!   `Compiler::RequestCompilerRow` field, not a second set of flags
//!   (mechanism: field type).
//! - `MUST` use the host's separator: `Default` sets `Separator` to
//!   `std::path::MAIN_SEPARATOR`, because the roots were composed with
//!   `Path::join`.
//!
//! ## Limits
//!
//! - The struct does not discover a root; `Entry` is passed in by the caller.
//! - `Exclude` fragments are matched as substrings of the slash-normalised full
//!   path, the same rule `CLI::Path::Walk` uses.

pub mod ImplDefault;

pub mod New;

/// The compilation request: roots, pattern, options and output.
#[derive(Debug, Clone)]
pub struct RequestCompileRow {
	/// The selected compilation roots, component by component.
	pub Entry: Vec<Vec<String>>,

	/// The separator the roots are split on.
	pub Separator: char,

	/// The suffix a file must carry to be compiled.
	pub Pattern: String,

	/// Path fragments the walk skips.
	///
	/// The compile walk and the default walk had two different answers to
	/// "which files": this one read no exclusion at all, so a tree with a
	/// 100 MB test corpus compiled all of it while `--Exclude` sat in
	/// `--help` doing nothing. The fragments are matched as substrings of the
	/// full path, the same rule `CLI::Path::Walk` uses.
	pub Exclude: Vec<String>,

	/// The typed compiler options.
	pub Config: Compiler::RequestCompilerRow,

	/// The directory the compiled files are written to.
	pub Output: String,
}

use crate::Configuration::Request::Compiler;
