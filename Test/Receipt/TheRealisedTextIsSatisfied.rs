//! # Test::Receipt::TheRealisedTextIsSatisfied: a receipt is satisfied by the output it was built from, with or without a payload check

/// A receipt is satisfied by the output it was built from, with or without a
/// payload check.
#[test]
pub fn Fn() {
	let Receipt = Receipt::Fn::Fn("module", "payload", "output")
		.expect("the receipt is built");

	assert!(Receipt::Satisfied::Fn(&Receipt, "output"));

	assert!(Receipt::SatisfiedFor::Fn(&Receipt, "payload", "output"));
}

use LibraryRest::Receipt;
