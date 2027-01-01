//! # Insert::Outcome: what one insertion did

/// What one insertion did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InsertOutcomeEnum {

	/// The text with the payload inserted.
	Inserted(String),

	/// The marker was already present.
	AlreadyPresent,

	/// The anchor was not found.
	Absent(String),

	/// The marker is present for a different payload.
	///
	/// A comment says a mutation ran; it does not say which payload ran. If the
	/// selected payload changed, the module carries the marker of an older
	/// realisation and re-inserting would duplicate it.
	Stale(String),

	/// The anchor occurs more than once, so the insertion point is ambiguous.
	///
	/// A first-match rule turns an upstream duplication into a silent edit of
	/// the wrong site. The count is reported so the caller can narrow the
	/// anchor.
	Ambiguous(usize),
}
