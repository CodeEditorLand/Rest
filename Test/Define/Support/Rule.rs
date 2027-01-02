//! # Test::Define::Support::Rule: a rule folding `isMacintosh` from `./platform.js` to `true`

/// A rule folding `isMacintosh` from `./platform.js` to `true`.
pub fn Fn() -> Define::Rule::DefineRuleRow {
	Define::Rule::DefineRuleRow {
		Export: "isMacintosh".to_string(),

		Global: String::new(),

		Literal: "true".to_string(),

		Member: String::new(),

		Object: String::new(),

		Source: "./platform.js".to_string(),
	}
}

use LibraryRest::Define;

use crate::Support::GlobalRule::Fn as GlobalRule;
