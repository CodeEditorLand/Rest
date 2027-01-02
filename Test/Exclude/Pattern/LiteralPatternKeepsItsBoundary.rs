//! # Test::Exclude::Pattern::LiteralPatternKeepsItsBoundary: a literal pattern still matches only on a segment boundary

/// A literal pattern still matches only on a segment boundary.
#[test]
pub fn Fn() {
	assert!(Exclude::Pattern::Matches::Fn(
		"vs/workbench/contrib/a/b.js",
		"contrib/a/b.js"
	));

	assert!(!Exclude::Pattern::Matches::Fn(
		"vs/workbench/contrib/xa/b.js",
		"contrib/a/b.js"
	));
}

use LibraryRest::Exclude;
