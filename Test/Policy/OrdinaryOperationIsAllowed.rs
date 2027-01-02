//! # Test::Policy::OrdinaryOperationIsAllowed: an ordinary operation is allowed by `Review`

/// An ordinary operation is allowed by `Review`.
#[test]
pub fn Fn() {
	assert_eq!(
		Policy::Review::Fn("Replace"),
		Policy::Decision::PolicyDecisionEnum::Allow
	);
}

use LibraryRest::Policy;
