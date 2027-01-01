//! # Configuration::Request::Compile::New: the request Rest makes
//!
//! ## Contract
//!
//! - `Fn(Entry, Exclude, Output) -> Self`: Rest's own request - the host's
//!   separator and the `.ts` suffix, with only roots, exclusions and output
//!   taken from the caller.
//!
//! ## Limits
//!
//! - The separator is not the `/` this struct defaults to: on a host whose
//!   separator is not `/`, a root composed by `Path::join` and split on `/`
//!   would split in the wrong place.

impl RequestCompileRow {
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
		Entry: Vec<Vec<String>>,

		Exclude: Vec<String>,

		Output: String,
	) -> Self {
		// Rest's own request differs from the default in three fields.
		// Spreading the default rather than restating it means the two cannot
		// drift, and a caller reading this can see what Rest decides.
		Self { Entry, Exclude, Output, ..Self::default() }
	}
}

use super::RequestCompileRow;
