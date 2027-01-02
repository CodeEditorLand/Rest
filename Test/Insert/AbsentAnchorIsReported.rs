//! # Test::Insert::AbsentAnchorIsReported: a missing anchor is reported with the anchor text

/// A missing anchor is reported with the anchor text.
#[test]
pub fn Fn() {
	assert_eq!(
		Insert::Fn::Fn(
			"const b = 2;\n",
			"const a = 1;",
			"call();",
			"/* __LAND_MARK__ */"
		),
		Insert::Outcome::InsertOutcomeEnum::Absent("const a = 1;".to_string())
	);
}

use LibraryRest::Insert;
