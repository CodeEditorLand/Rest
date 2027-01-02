//! # Test::Exclude::Path::UnrelatedPathIsNotOwned: an editor model path is owned by no family

/// An editor model path is owned by no family.
#[test]
pub fn Fn() {
	assert!(Exclude::Path::Fn("vs/editor/common/model.js").is_empty());
}

use LibraryRest::Exclude;
