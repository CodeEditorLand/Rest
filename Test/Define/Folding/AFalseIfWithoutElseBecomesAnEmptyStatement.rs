//! # Test::Define::Folding::AFalseIfWithoutElseBecomesAnEmptyStatement: a false `else if` without an `else` becomes an empty statement

/// A false `else if` without an `else` becomes an empty statement.
#[test]
pub fn Fn() {
	let Rules = [Define::Rule::DefineRuleRow {
		Export: "isWeb".to_string(),

		Global: String::new(),

		Literal: "false".to_string(),

		Member: String::new(),

		Object: String::new(),

		Source: "./platform.js".to_string(),
	}];

	let Out = Define::Fn::Fn(
		"import { isWeb } from \"./platform.js\";\nif (a) { A(); } else if \
		 (isWeb) { B(); }\n",
		"vs/workbench/browser/parts/titlebar/titlebarPart.js",
		&Rules,
	)
	.expect("parses")
	.expect("the rule owns the module");

	assert!(Out.contains("else ;"), "{Out}");

	assert!(!Out.contains("B();"), "{Out}");
}

use LibraryRest::Define;

use crate::Support::{GlobalRule::Fn as GlobalRule, Rule::Fn as Rule};
