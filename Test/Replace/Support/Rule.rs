//! # Test::Replace::Support::Rule: one rule

/// One rule.
pub fn Fn(Find: &str, With: &str) -> Replace::Literal::Rule::LiteralRuleRow {
	Replace::Literal::Rule::LiteralRuleRow {
		Find: Find.to_string(),

		With: With.to_string(),
	}
}

use LibraryRest::Replace;

use crate::Support::Source::Const as Source;
