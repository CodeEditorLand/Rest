//! # Test::Exclude::Pattern::TrailingStarIsASubtree: a trailing `*` keeps its historic meaning: everything under the directory

/// A trailing `*` keeps its historic meaning: everything under the directory.
#[test]
pub fn Fn() {
	assert!(Exclude::Pattern::Matches::Fn(
		"vs/workbench/contrib/surveys/browser/a.js",
		"/workbench/contrib/surveys/*"
	));

	assert!(Exclude::Pattern::Matches::Fn(
		"vs/workbench/contrib/surveys/browser/deep/a.js",
		"/workbench/contrib/surveys/*"
	));
}

use LibraryRest::Exclude;
