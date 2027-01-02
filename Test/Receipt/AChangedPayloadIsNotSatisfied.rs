//! # Test::Receipt::AChangedPayloadIsNotSatisfied: a different payload is not satisfied for the same output

/// A different payload is not satisfied for the same output.
#[test]
pub fn Fn() {
	let Receipt = Receipt::Fn::Fn("module", "payload", "output")
		.expect("the receipt is built");

	assert!(!Receipt::SatisfiedFor::Fn(&Receipt, "other", "output"));
}

use LibraryRest::Receipt;
