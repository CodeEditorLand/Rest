//! # Test::Policy::EverySensitiveOperationIsRefused: every operation `Policy::Sensitive` names is refused by `Review`

/// Every operation `Policy::Sensitive` names is refused by `Review`.
#[test]
pub fn Fn() {
	let Names = Policy::Sensitive::Fn();

	assert_eq!(Names.len(), 5);

	for Each in &Names {
		assert_eq!(
			Policy::Review::Fn(Each),
			Policy::Decision::PolicyDecisionEnum::Refuse,
			"{}",
			Each
		);
	}
}

use LibraryRest::Policy;
