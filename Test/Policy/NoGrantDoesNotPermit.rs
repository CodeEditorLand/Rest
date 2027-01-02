//! # Test::Policy::NoGrantDoesNotPermit: a sensitive operation with no grants is refused

/// A sensitive operation with no grants is refused.
#[test]
pub fn Fn() {
	assert_eq!(
		Policy::Permit::Fn("StripWebviewIframeSandbox", &[]),
		Policy::Decision::PolicyDecisionEnum::Refuse
	);
}

use LibraryRest::Policy;
