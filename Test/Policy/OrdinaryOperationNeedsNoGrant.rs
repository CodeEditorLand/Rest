//! # Test::Policy::OrdinaryOperationNeedsNoGrant: an ordinary operation is allowed with no grants

/// An ordinary operation is allowed with no grants.
#[test]
pub fn Fn() {
	assert_eq!(
		Policy::Permit::Fn("Replace", &[]),
		Policy::Decision::PolicyDecisionEnum::Allow
	);
}

use LibraryRest::Policy;
