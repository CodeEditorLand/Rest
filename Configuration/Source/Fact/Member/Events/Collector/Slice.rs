//! # Fact::Member::Events::Collector::Slice: clamp a source slice
//!
//! ## Contract
//!
//! - `Slice(&self, <Start>, <End>) -> &'a str`: the source slice for a span,
//!   clamped to the text length.
//!
//! ## Limits
//!
//! - An inverted range collapses to an empty slice.

impl<'a> EventsCollectorRow<'a> {
	/// The source slice for a span, clamped to the text length.
	pub(super) fn Slice(&self, Start: u32, End: u32) -> &'a str {
		let From = (Start as usize).min(self.Text.len());

		let To = (End as usize).min(self.Text.len()).max(From);

		&self.Text[From..To]
	}
}

use super::EventsCollectorRow;
