//! # Test::Define::Support::GlobalRule: a global rule folding `<Name>` to `<Literal>`

/// A global rule folding `<Name>` to `<Literal>`.
pub fn Fn(Name: &str, Literal: &str) -> Define::Rule::DefineRuleRow {
	Define::Rule::DefineRuleRow {
		Export: String::new(),

		Global: Name.to_string(),

		Literal: Literal.to_string(),

		Member: String::new(),

		Object: String::new(),

		Source: String::new(),
	}
}

use LibraryRest::Define;

use crate::Support::Rule::Fn as Rule;
