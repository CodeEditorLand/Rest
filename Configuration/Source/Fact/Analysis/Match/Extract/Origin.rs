//! # Fact::Analysis::Match::Extract::Origin: the `<file>:<line>` origin of a byte offset
//!
//! ## Contract
//!
//! - `Fn(&Index::ExtractIndexRow, <Relative>, <Offset>) -> String`: the
//!   `<Relative>` path and the 1-based line of `<Offset>` joined by `:`.
//! - Refuses nothing: an offset past the text length answers its last line
//!   (mechanism: `Index::ExtractIndexRow::Line`).
//!
//! ## Limits
//!
//! - The line comes from the caller's index; a text other than the one the
//!   index was built from answers that other text's line.
//! - Does not read the file or resolve the path.

/// The `<file>:<line>` origin of one byte offset.
pub fn Fn(
	Lines: &super::Index::ExtractIndexRow,

	Relative: &str,

	Offset: u32,
) -> String {
	format!("{Relative}:{}", Lines.Line(Offset))
}
