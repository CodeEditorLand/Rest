//! # Fact::Declaration::Schemas::Collector::Slice: slice and collapse whitespace
//!
//! ## Contract
//!
//! - `Slice(&self, <Start>, <End>) -> String`: slices `Start..End` clamped to
//!   the source and collapses whitespace to single spaces.
//!
//! ## Limits
//!
//! - An inverted range collapses to an empty string.

impl<'a> SchemasCollectorRow<'a> {
	/// Slice `Start..End` clamped to the source and collapse whitespace.
	pub(crate) fn Slice(&self, Start: u32, End: u32) -> String {
		let From = (Start as usize).min(self.Text.len());

		let To = (End as usize).min(self.Text.len());

		self.Text[From..To].split_whitespace().collect::<Vec<_>>().join(" ")
	}
}

use super::super::SchemasCollectorRow;
