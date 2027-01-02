//! # Test::Define::Rewriting::AnObjectShorthandBecomesAKeyedProperty: a folded object shorthand becomes an explicit keyed property

/// A folded object shorthand becomes an explicit keyed property.
#[test]
pub fn Fn() {
	let Rules = [
		Define::Rule::DefineRuleRow {
			Export: "isWeb".to_string(),

			Global: String::new(),

			Literal: "false".to_string(),

			Member: String::new(),

			Object: String::new(),

			Source: "./platform.js".to_string(),
		},
		Define::Rule::DefineRuleRow {
			Export: "isMobile".to_string(),

			Global: String::new(),

			Literal: "false".to_string(),

			Member: String::new(),

			Object: String::new(),

			Source: "./platform.js".to_string(),
		},
	];

	let Out = Define::Fn::Fn(
		"import { isWeb, isMobile } from \"./platform.js\";\nconst Flags = { \
		 isWeb, isMobile };\n",
		"vs/sessions/browser/workbenchFactory.js",
		&Rules,
	)
	.expect("parses")
	.expect("the rules own the module");

	assert!(Out.contains("{ isWeb: false, isMobile: false }"), "{Out}");

	assert!(!Out.contains("platform.js"), "{Out}");
}

use LibraryRest::Define;

use crate::Support::{GlobalRule::Fn as GlobalRule, Rule::Fn as Rule};
