//! # Fact::Analysis::Match::Extract::Index::Line: the line holding a byte offset
//!
//! ## Contract
//!
//! - `Line(<Offset>) -> u32`: the 1-based line holding `<Offset>`, clamped to
//!   the text length (mechanism: binary search over the starts).
//! - `MUST` answer the same line as counting `\n` bytes before the clamped
//!   offset, in O(log lines) rather than O(offset) (mechanism: `Starts`).
//!
//! ## Limits
//!
//! - Line breaks are `\n` only; a lone `\r` is not a line start.

impl ExtractIndexRow {

	/// The 1-based line of a byte offset, clamped to the text length.
	pub fn Line(&self, Offset:u32) -> u32 {
		match self.Starts.binary_search(&Offset) {
			Ok(Found) => (Found + 1) as u32,

			Err(Next) => Next as u32,
		}
	}
}

use super::ExtractIndexRow;
