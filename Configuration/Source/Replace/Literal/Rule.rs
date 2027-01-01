//! # Replace::Literal::Rule: one literal rewrite

/// One literal rewrite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiteralRuleRow {
	/// The exact text to find.
	pub Find: String,

	/// The text that replaces it.
	pub With: String,
}
