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

#[path = "Receipt/TheRealisedTextIsSatisfied.rs"]
pub mod TheRealisedTextIsSatisfied;
#[path = "Receipt/AStaleModuleIsNotSatisfied.rs"]
pub mod AStaleModuleIsNotSatisfied;
#[path = "Receipt/AChangedPayloadIsNotSatisfied.rs"]
pub mod AChangedPayloadIsNotSatisfied;
#[path = "Receipt/AReceiptThatNamesNothingIsRefused.rs"]
pub mod AReceiptThatNamesNothingIsRefused;
#[path = "Receipt/TheMarkerAndTheReceiptAgreeAboutThePayload.rs"]
pub mod TheMarkerAndTheReceiptAgreeAboutThePayload;
