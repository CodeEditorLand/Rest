//! # Test::Define::Rewriting::ABareProductServiceReadBecomesItsLiteral: a parameter rule folds a bare `productService.<Member>` read to its literal

/// A parameter rule folds a bare `productService.<Member>` read to its
/// literal.
#[test]
pub fn Fn() {
	let Rules = [Define::Rule::DefineRuleRow {
		Export: String::new(),

		Global: String::new(),

		Literal: "\".fiddee\"".to_string(),

		Member: "dataFolderName".to_string(),

		Object: "productService".to_string(),

		Source: String::new(),
	}];

	let Out = Define::Fn::Fn(
		"class C { constructor(productService) { this.dir = \
		 productService.dataFolderName; } }\n",
		"vs/platform/environment/common/environmentService.js",
		&Rules,
	)
	.expect("parses")
	.expect("the parameter rule owns the module");

	assert!(Out.contains("this.dir = \".fiddee\";"), "{Out}");

	assert!(!Out.contains("productService.dataFolderName"), "{Out}");
}

use LibraryRest::Define;

use crate::Support::{GlobalRule::Fn as GlobalRule, Rule::Fn as Rule};
