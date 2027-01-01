//! # Fact::Declaration::Schemas::Collector::Line: the 1-based line at an offset
//!
//! ## Contract
//!
//! - `Line(&self, <Start>) -> u32`: the 1-based line at `Start`.
//!
//! ## Limits
//!
//! - It delegates to the line index built over the source.

impl<'a> SchemasCollectorRow<'a> {

	/// The 1-based line at `Start`.
	pub(crate) fn Line(&self, Start:u32) -> u32 { self.Lines.Line(Start) }
}

use super::super::SchemasCollectorRow;
