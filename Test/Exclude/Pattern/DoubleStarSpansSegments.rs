//! # Test::Exclude::Pattern::DoubleStarSpansSegments: `**` spans any number of segments; the previous matcher treated it literally

/// `**` spans any number of segments; the previous matcher treated it
/// literally.
#[test]
pub fn Fn() {
	assert!(Exclude::Pattern::Matches::Fn(
		"vs/platform/test/common/foo.test.js",
		"**/test/**"
	));

	assert!(Exclude::Pattern::Matches::Fn("vs/test/a.js", "**/test/**"));

	assert!(!Exclude::Pattern::Matches::Fn(
		"vs/platform/common/foo.js",
		"**/test/**"
	));
}

use LibraryRest::Exclude;
