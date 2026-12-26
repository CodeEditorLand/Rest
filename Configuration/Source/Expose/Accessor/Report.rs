//! # Expose::Accessor::Report: what the accessor file pass wrote

/// What the accessor file pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Struct {

	/// The accessor file whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// Whether the accessor file already held the compiled text.
	pub Unchanged:usize,
}

use std::path::PathBuf;
