//! # Test::Receipt::AReceiptThatNamesNothingIsRefused: an empty or whitespace subject and an empty payload yield `None`

/// An empty or whitespace subject and an empty payload yield `None`.
#[test]
pub fn Fn() {
	assert_eq!(Receipt::Fn::Fn("", "payload", "output"), None);

	assert_eq!(Receipt::Fn::Fn("module", "", "output"), None);

	assert_eq!(Receipt::Fn::Fn("   ", "payload", "output"), None);
}

use LibraryRest::Receipt;
