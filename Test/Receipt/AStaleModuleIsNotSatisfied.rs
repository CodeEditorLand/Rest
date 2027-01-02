//! # Test::Receipt::AStaleModuleIsNotSatisfied: a module carrying the marker for the operation but different bytes is not satisfied

/// A module carrying the marker for the operation but different bytes is not
/// satisfied.
#[test]
pub fn Fn() {
	let Receipt = Receipt::Fn::Fn("module", "payload", "output")
		.expect("the receipt is built");

	// The module carries the marker for this operation, but its bytes are not
	// the realisation the receipt describes.

	assert!(!Receipt::Satisfied::Fn(
		&Receipt,
		"/* __LAND_MARKER__ payload:deadbeefdeadbeef */\noutput plus an edit"
	));
}

use LibraryRest::Receipt;
