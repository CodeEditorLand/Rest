//! # Test::SubstituteInfer: the contract is checked against the modules
//!
//! ## Contract
//!
//! - `Substitute::Infer::Fn(<Text>, <FilePath>) ->
//!   Result<Infer::Surface::InferSurface, Vec<String>>`: a named function,
//!   const and class export appear in `Names`; an `export type` lands in
//!   `Types` with `Names` empty; re-export specifiers appear under their
//!   exported names; `export *` sets `Opaque`; `export default` sets `Default`;
//!   a parse error returns `Err`.
//! - `Substitute::Infer::Verify::Fn(<Contract>, <Original>, <Provider>) ->
//!   Vec<Infer::Gap::InferGap>`: a contract whose names exist on both sides
//!   verifies with no gaps; an absent provider export, original export or
//!   required default yields a `Gap` with
//!   `Resolution::InferResolution::Absent`.
//! - Refuses to call an open surface absent: with `export *` a missing name
//!   yields `Resolution::InferResolution::Unresolved`, while a missing required
//!   default stays `Absent` (mechanism: `Resolution::InferResolution` match).
//! - `MUST` compare the whole name set, so an extra export is as visible as a
//!   missing one (mechanism: `assert_eq!` against `Set`).
//!
//! ## Limits
//!
//! - Fixtures are single synthetic modules; conditional exports,
//!   `module.exports` and cross-file re-export resolution are not exercised.
//! - Does not check contracts against the pinned upstream tree; the
//!   `Substitute` suite owns that witness.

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

#[path = "SubstituteInfer/Support.rs"]
pub mod Support;
#[path = "SubstituteInfer/Surface.rs"]
pub mod Surface;
#[path = "SubstituteInfer/Verify.rs"]
pub mod Verify;
