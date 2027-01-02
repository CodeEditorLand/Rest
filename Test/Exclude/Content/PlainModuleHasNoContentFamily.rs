//! # Test::Exclude::Content::PlainModuleHasNoContentFamily: a plain module with no matching content text is owned by no content family

/// A plain module with no matching content text is owned by no content family.
#[test]
pub fn Fn() {
	assert!(Exclude::Content::Fn("export const A = 1;").is_empty());
}

use LibraryRest::Exclude;
