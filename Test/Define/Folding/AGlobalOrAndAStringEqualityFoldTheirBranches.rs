//! # Test::Define::Folding::AGlobalOrAndAStringEqualityFoldTheirBranches: a global `||` condition and a string equality fold to their taken branches

/// A global `||` condition and a string equality fold to their taken
/// branches.
#[test]
pub fn Fn() {
	let Rules = [
		GlobalRule("__OTLPEnabled__", "true"),
		GlobalRule("__DEV__", "false"),
		GlobalRule("Tier", "\"Node\""),
	];

	let Out = Define::Fn::Fn(
		"function F() { if (!__OTLPEnabled__ || !__DEV__) { return; } \
		 }\nif (Tier === \"Node\") { Node(); } else { Mountain(); }\n",
		"vs/base/common/foo.js",
		&Rules,
	)
	.expect("parses")
	.expect("the global rules own the module");

	assert!(Out.contains("return;"), "taken branch kept: {Out}");

	assert!(!Out.contains("if ("), "both conditions folded: {Out}");

	assert!(Out.contains("Node();"), "taken branch kept: {Out}");

	assert!(!Out.contains("Mountain();"), "dead branch dropped: {Out}");
}

use LibraryRest::Define;

use crate::Support::{GlobalRule::Fn as GlobalRule, Rule::Fn as Rule};
