//! # Test::Define::Rewriting::AGlobalRuleFoldsANegatedBranchAndAShadowedLocalStays: a global rule folds a negated branch and leaves a shadowed local and its branch unchanged

/// A global rule folds a negated branch and leaves a shadowed local and its
/// branch unchanged.
#[test]
pub fn Fn() {
	let Rules = [GlobalRule("__DEV__", "true")];

	let Out = Define::Fn::Fn(
		"if (!__DEV__) { Debug(); }\nfunction F() { const __DEV__ = false; if \
		 (!__DEV__) { Local(); } }\n",
		"vs/base/common/foo.js",
		&Rules,
	)
	.expect("parses")
	.expect("the global rule owns the module");

	assert!(!Out.contains("Debug();"), "dead branch dropped: {Out}");

	assert!(
		Out.contains("const __DEV__ = false;"),
		"shadowed local kept: {Out}"
	);

	assert!(
		Out.contains("if (!__DEV__) { Local(); }"),
		"shadowed branch kept: {Out}"
	);
}

use LibraryRest::Define;

use crate::Support::{GlobalRule::Fn as GlobalRule, Rule::Fn as Rule};
