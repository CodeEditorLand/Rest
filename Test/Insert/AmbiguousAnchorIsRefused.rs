//! # Test::Insert::AmbiguousAnchorIsRefused: two occurrences of the anchor are refused, not resolved by order

/// Two occurrences of the anchor are refused, not resolved by order.
#[test]
pub fn Fn() {
	assert_eq!(
		Insert::Fn::Fn(
			"a.then(() => 1);\nb.then(() => 1);\n",
			".then(() => 1)",
			".catch()",
			"/* stamp */"
		),
		Insert::Outcome::InsertOutcomeEnum::Ambiguous(2)
	);
}

use LibraryRest::Insert;
