//! # Test::Disable: a selected subject owns a module, not a filename list
//!
//! ## Contract
//!
//! - Suite over `Disable::Fn(&[Selection], <Module>, <Text>) -> Outcome`: every
//!   witness module is disabled to `Disable::Body`, every witness selection
//!   names a non-empty subject, a caller-supplied selection owns only its
//!   module, backslash paths are normalised, and an already-disabled body
//!   reports `AlreadyDisabled`.
//! - Refuses a suffix match without a segment boundary:
//!   `vendor/update.contribution.js` is `NotOwned` (mechanism: segment-boundary
//!   match).
//! - Refuses a second disable: an already-disabled body is not rewritten
//!   (mechanism: `Outcome::AlreadyDisabled`).
//!
//! ## Limits
//!
//! - Uses string fixtures only; it does not write or read files.
//! - Exercises the witness selections and one synthetic caller selection, not
//!   every possible subject or module.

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

#[path = "Disable/Support.rs"]
pub mod Support;
#[path = "Disable/EveryWitnessModuleIsDisabled.rs"]
pub mod EveryWitnessModuleIsDisabled;
#[path = "Disable/EveryWitnessSelectionNamesASubject.rs"]
pub mod EveryWitnessSelectionNamesASubject;
#[path = "Disable/SelectionOwnsItsModuleOnly.rs"]
pub mod SelectionOwnsItsModuleOnly;
#[path = "Disable/TailWithoutSegmentIsNotOwned.rs"]
pub mod TailWithoutSegmentIsNotOwned;
#[path = "Disable/UnrelatedModuleIsNotOwned.rs"]
pub mod UnrelatedModuleIsNotOwned;
#[path = "Disable/AlreadyDisabledIsNotRewritten.rs"]
pub mod AlreadyDisabledIsNotRewritten;
#[path = "Disable/BackslashPathIsNormalised.rs"]
pub mod BackslashPathIsNormalised;
#[path = "Disable/LivenessGuard.rs"]
pub mod LivenessGuard;
#[path = "Disable/LivenessGuardIgnoresDecoySpecifiers.rs"]
pub mod LivenessGuardIgnoresDecoySpecifiers;
#[path = "Disable/UpstreamUpdateDeliveryRestored.rs"]
pub mod UpstreamUpdateDeliveryRestored;
#[path = "Disable/UpstreamSettingsSyncRestored.rs"]
pub mod UpstreamSettingsSyncRestored;
#[path = "Disable/RetainedMatchesModuleSuffixWithSegmentBoundary.rs"]
pub mod RetainedMatchesModuleSuffixWithSegmentBoundary;
