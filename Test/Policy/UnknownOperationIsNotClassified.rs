//! # Test::Policy::UnknownOperationIsNotClassified: an unclassified operation is `Unknown` to `Review` and refused by `Permit`

/// An unclassified operation is `Unknown` to `Review` and refused by `Permit`.
#[test]
pub fn Fn() {
	assert_eq!(
		Policy::Review::Fn("ReplaceSearchService"),
		Policy::Decision::PolicyDecisionEnum::Unknown
	);

	assert_eq!(
		Policy::Permit::Fn("ReplaceSearchService", &[]),
		Policy::Decision::PolicyDecisionEnum::Refuse,
		"an unclassified operation never acquires authority"
	);
}

use LibraryRest::Policy;
