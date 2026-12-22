//! # Test::Receipt: the bytes decide, not the comment
//!
//! ## Contract
//!
//! - Suite over `Receipt::Fn(<Subject>, <Payload>, <Output>)`,
//!   `Receipt::Satisfied` and `Receipt::SatisfiedFor`: a realised text is
//!   satisfied, a stale module carrying a marker is not, a changed payload is
//!   not, and a receipt naming nothing is `None`.
//! - `MUST` derive the receipt's `Payload` from `Receipt::Fingerprint`, so the
//!   marker and the receipt agree about the payload (mechanism: `assert_eq!` on
//!   `Receipt.Payload`).
//! - `MUST` refuse an empty or whitespace subject, and an empty payload, as
//!   `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not test a whitespace-only payload, only an empty one, nor a
//!   whitespace-only output.
//! - Does not read a marker from a module; the stale case supplies the marker
//!   text by hand.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use LibraryRest::Receipt;

/// A receipt is satisfied by the output it was built from, with or without a
/// payload check.
#[test]
fn TheRealisedTextIsSatisfied() {
	let Receipt = Receipt::Fn("module", "payload", "output")
		.expect("the receipt is built");

	assert!(Receipt::Satisfied(&Receipt, "output"));

	assert!(Receipt::SatisfiedFor(&Receipt, "payload", "output"));
}

/// A module carrying the marker for the operation but different bytes is not
/// satisfied.
#[test]
fn AStaleModuleIsNotSatisfied() {
	let Receipt = Receipt::Fn("module", "payload", "output")
		.expect("the receipt is built");

	// The module carries the marker for this operation, but its bytes are not
	// the realisation the receipt describes.

	assert!(!Receipt::Satisfied(
		&Receipt,
		"/* __LAND_MARKER__ payload:deadbeefdeadbeef */\noutput plus an edit"
	));
}

/// A different payload is not satisfied for the same output.
#[test]
fn AChangedPayloadIsNotSatisfied() {
	let Receipt = Receipt::Fn("module", "payload", "output")
		.expect("the receipt is built");

	assert!(!Receipt::SatisfiedFor(&Receipt, "other", "output"));
}

/// An empty or whitespace subject and an empty payload yield `None`.
#[test]
fn AReceiptThatNamesNothingIsRefused() {
	assert_eq!(Receipt::Fn("", "payload", "output"), None);

	assert_eq!(Receipt::Fn("module", "", "output"), None);

	assert_eq!(Receipt::Fn("   ", "payload", "output"), None);
}

/// The receipt's `Payload` equals the fingerprint of the payload.
#[test]
fn TheMarkerAndTheReceiptAgreeAboutThePayload() {
	let Payload = "ExposeAccessor(instantiationService);";

	let Receipt =
		Receipt::Fn("module", Payload, "output").expect("the receipt is built");

	assert_eq!(Receipt.Payload, Receipt::Fingerprint(Payload));
}
