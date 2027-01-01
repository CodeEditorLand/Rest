//! # Replace::Literal::Outcome: what one replacement pass did

/// What one replacement pass did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiteralOutcomeEnum {
	/// The text changed; these literals were absent and were not applied.
	Changed {
		/// The new text.
		Text: String,

		/// The literals that were not found.
		Absent: Vec<String>,
	},

	/// The marker was already present, so nothing was rewritten.
	Unchanged,

	/// No literal matched; carries the literals that were absent.
	Absent(Vec<String>),
}
