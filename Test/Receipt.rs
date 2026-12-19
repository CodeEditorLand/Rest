//! # Test::Receipt: the bytes decide, not the comment
//!
//! ## What this is
//!
//! `Receipt::Fn` and `Satisfied` over a realisation, a stale module, a changed
//! payload, and a receipt that names nothing.
//!
//! ## Why it exists
//!
//! The finding is that a marker proves a comment exists, not that this payload
//! ran on this text. `AStaleModuleIsNotSatisfied` is that distinction: the
//! module carries the marker, and the receipt still refuses it.
//!
//! ## What it refuses
//!
//! - An empty subject or payload counting as evidence.
//! - A payload match alone: the output must match too.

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

use Rest::Receipt;

#[test]
fn TheRealisedTextIsSatisfied() {
	let Receipt = Receipt::Fn("module", "payload", "output")
		.expect("the receipt is built");

	assert!(Receipt::Satisfied(&Receipt, "output"));

	assert!(Receipt::SatisfiedFor(&Receipt, "payload", "output"));
}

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

#[test]
fn AChangedPayloadIsNotSatisfied() {
	let Receipt = Receipt::Fn("module", "payload", "output")
		.expect("the receipt is built");

	assert!(!Receipt::SatisfiedFor(&Receipt, "other", "output"));
}

#[test]
fn AReceiptThatNamesNothingIsRefused() {
	assert_eq!(Receipt::Fn("", "payload", "output"), None);

	assert_eq!(Receipt::Fn("module", "", "output"), None);

	assert_eq!(Receipt::Fn("   ", "payload", "output"), None);
}

#[test]
fn TheMarkerAndTheReceiptAgreeAboutThePayload() {
	let Payload = "ExposeAccessor(instantiationService);";

	let Receipt =
		Receipt::Fn("module", Payload, "output").expect("the receipt is built");

	assert_eq!(Receipt.Payload, Receipt::Fingerprint(Payload));
}
