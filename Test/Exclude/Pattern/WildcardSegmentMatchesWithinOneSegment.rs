//! # Test::Exclude::Pattern::WildcardSegmentMatchesWithinOneSegment: a wildcard inside a segment matches that segment only

/// A wildcard inside a segment matches that segment only.
#[test]
pub fn Fn() {
	assert!(Exclude::Pattern::Matches::Fn(
		"vs/platform/electron-main/main.js",
		"**/electron-*/**"
	));

	assert!(!Exclude::Pattern::Matches::Fn(
		"vs/platform/electron-browser/main.js",
		"**/electron-main/**"
	));
}

use LibraryRest::Exclude;
