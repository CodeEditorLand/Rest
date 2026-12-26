//! # Apply::Report: what one run realised

/// What one run realised.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Struct {

	/// Modules whose bytes were replaced.
	pub Written:Vec<PathBuf>,

	/// Modules that already held the materialised text.
	pub Unchanged:usize,

	/// Contracts that could not be realised, with the reason.
	pub Refused:Vec<Refusal>,
}

use std::path::PathBuf;

use super::Refusal::Struct as Refusal;
