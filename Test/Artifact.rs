//! # Test::Artifact: a provider lands where the contract names it
//!
//! ## Contract
//!
//! - Suite over `Artifact::Operation::Fn::Fn(&[Candidate]) -> Outcome`: an inline data-URI
//!   body is written, an identical inline body leaves the destination mtime
//!   unchanged, the first existing candidate wins, missing sources report
//!   `Missing`, a fresh destination is `Unchanged`, changed bytes are
//!   `Published`, a recursive tree is copied, and a differing destination with
//!   `Force` false reports `Conflict` and keeps its bytes.
//! - `MUST NOT` share a fixture directory: each test owns and clears
//!   `CARGO_TARGET_TMPDIR/Artifact/<Name>` (mechanism: `Root`).
//! - `MUST NOT` assert on the outcome alone: the bytes on disk and the mtime
//!   are read back (mechanism: `std::fs::read_to_string` and `metadata`).
//!
//! ## Limits
//!
//! - Does not exercise `Outcome::Refused` or non-empty `Candidate::Exclude`
//!   patterns; `Exclude` owns pattern matching.
//! - Freshness is observed through the destination mtime, not through a
//!   filesystem watch.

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


#[path = "Artifact/Support.rs"]
pub mod Support;
#[path = "Artifact/Inline.rs"]
pub mod Inline;
#[path = "Artifact/Operation.rs"]
pub mod Operation;
