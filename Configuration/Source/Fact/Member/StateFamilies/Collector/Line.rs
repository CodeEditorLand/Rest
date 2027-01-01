//! # Fact::Member::StateFamilies::Collector::Line: the 1-based line at an offset
//!
//! ## Contract
//!
//! - `Line(&self, <Offset>) -> u32`: the 1-based line at a byte offset, clamped
//!   to the text length.
//!
//! ## Limits
//!
//! - Counts `\n` bytes only.

impl<'a> StateFamiliesCollectorRow<'a> {
	/// The 1-based line at `Offset`.
	pub(super) fn Line(&self, Offset: u32) -> u32 {
		let At = (Offset as usize).min(self.Text.len());

		self.Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
	}
}

use super::StateFamiliesCollectorRow;
