//! # Compiler::Output::Emit::Fn: finish the emitted text
//!
//! ## Contract
//!
//! - `Fn(Code: String, Map: Option<String>, Output: &Path) -> Struct`: appends
//!   a `//# sourceMappingURL=` comment only when `Map` is `Some`, then inlines
//!   runtime helpers through `Inline::Runtime::Fn`.
//! - Refuses a comment without a map: the comment is appended only when `Map`
//!   is `Some` (mechanism: `match &Map`).
//! - `MUST` append the comment before inlining (mechanism: call order).
//!
//! ## Limits
//!
//! - It does not verify that the map file was written.
//! - The comment uses the output file name; a missing file name falls back to
//!   the empty string.

/// Finish the emitted text: map comment, then the inlined runtime.
pub fn Fn(Code:String, Map:Option<String>, Output:&Path) -> OutputEmit {

	let Code = match &Map {
		// The comment is what makes the map discoverable at runtime; a map
		// file nobody references is dead weight.
		Some(_) => {
			format!(
				"{}\n//# sourceMappingURL={}.map\n",

				Code,

				R!(Output
					.file_name()
					.map(|Each| R!(Each |> Lossy))
					|> Default)
			)
		},

		None => Code,
	};

	let Code = crate::Inline::Runtime::Fn::Fn(Code);

	OutputEmit { Code, Map }
}

use std::path::Path;

use super::OutputEmit;
