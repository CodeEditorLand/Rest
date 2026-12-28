//! # Fact::Analysis::Match::Extract::Key::Spelling: one `Arg` spelling split in two
//!
//! ## Contract
//!
//! - `Fn(<Arg>) -> (usize, Option<&str>)`: the argument index and, for an
//!   `index.property` spelling, the property name after the first `.`.
//! - `MUST` fall back to index 0 when the index part does not parse as a
//!   `usize` (mechanism: `parse().unwrap_or(0)`).
//! - `MUST` split only at the first `.` (mechanism: `split_once`).
//!
//! ## Limits
//!
//! - Does not validate that the index names an existing argument.
//! - A property name containing `.` keeps its remainder verbatim.

/// The argument index and optional property name of one `Arg` spelling.
pub fn Fn(Arg:&str) -> (usize, Option<&str>) {

	match Arg.split_once('.') {
		Some((Index, Prop)) => {
			(Index.parse::<usize>().unwrap_or(0), Some(Prop))
		},

		None => (Arg.parse::<usize>().unwrap_or(0), None),
	}
}
