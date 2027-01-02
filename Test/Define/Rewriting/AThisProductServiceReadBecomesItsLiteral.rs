//! # Test::Define::Rewriting::AThisProductServiceReadBecomesItsLiteral: a receiver rule folds `this.productService.<Member>` to its literal

/// A receiver rule folds `this.productService.<Member>` to its literal.
#[test]
pub fn Fn() {
	let Rules = [Define::Rule::DefineRuleRow {
		Export: String::new(),

		Global: String::new(),

		Literal: "\".fiddee\"".to_string(),

		Member: "dataFolderName".to_string(),

		Object: "this.productService".to_string(),

		Source: String::new(),
	}];

	let Out = Define::Fn::Fn(
		"class C { m() { return this.productService.dataFolderName; } }\n",
		"vs/platform/environment/common/environmentService.js",
		&Rules,
	)
	.expect("parses")
	.expect("the receiver rule owns the module");

	assert!(Out.contains("return \".fiddee\";"), "{Out}");

	assert!(!Out.contains("this.productService.dataFolderName"), "{Out}");
}

use LibraryRest::Define;

use crate::Support::{GlobalRule::Fn as GlobalRule, Rule::Fn as Rule};
