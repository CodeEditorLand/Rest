//! # Test::Insert: the anchor is named, and its absence is reported
//!
//! ## Contract
//!
//! - Suite over `Insert::Fn::Fn(<Text>, <Anchor>, <Payload>, <Marker>) ->
//!   Outcome`: the payload lands on its own line after the anchor under a
//!   marker stamped with the payload fingerprint, a second insertion is
//!   `AlreadyPresent`, a missing anchor is `Absent(<Anchor>)`, and two
//!   occurrences are `Ambiguous(2)`.
//! - `MUST` refuse a marker for a different payload as `Stale`, while the same
//!   payload answers `AlreadyPresent` (mechanism: `Outcome::Stale` /
//!   `AlreadyPresent`).
//!
//! ## Limits
//!
//! - Exercises two literal anchors and a synthetic marker; no real module is
//!   compiled.
//! - Does not test an anchor that is the final text of the module, nor a marker
//!   without the `*/` suffix.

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

#[path = "Insert/PayloadFollowsTheAnchor.rs"]
pub mod PayloadFollowsTheAnchor;
#[path = "Insert/SecondInsertionIsAlreadyPresent.rs"]
pub mod SecondInsertionIsAlreadyPresent;
#[path = "Insert/AbsentAnchorIsReported.rs"]
pub mod AbsentAnchorIsReported;
#[path = "Insert/ImportAtTheTopOfAModule.rs"]
pub mod ImportAtTheTopOfAModule;
#[path = "Insert/AmbiguousAnchorIsRefused.rs"]
pub mod AmbiguousAnchorIsRefused;
#[path = "Insert/SingleAnchorStillInserts.rs"]
pub mod SingleAnchorStillInserts;
#[path = "Insert/MarkerForAnotherPayloadIsStale.rs"]
pub mod MarkerForAnotherPayloadIsStale;
