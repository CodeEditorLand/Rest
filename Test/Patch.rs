//! # Test::Patch: an edit is applied only to the bytes it was computed from
//!
//! ## Contract
//!
//! - Suite over `Patch::Fn(<Source>, <Edits>) -> Result<String, Refusal>`:
//!   replacements, insertions at both ends, CRLF text, an empty edit set and a
//!   multi-byte code point.
//! - `MUST` preserve bytes outside the spans: an unrelated edit leaves CRLF and
//!   neighbouring lines intact (mechanism: `assert_eq!` on the whole output).
//! - `MUST` refuse a reversed or out-of-range span as `Range`, a split code
//!   point as `Boundary`, overlapping spans as `Overlap`, two insertions at one
//!   point as `AmbiguousInsertion`, and bytes that differ from `Expected` as
//!   `Drift` (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - Does not exercise `Refusal::Capacity`.
//! - Uses byte offsets supplied by the test, not offsets computed from an AST.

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


#[path = "Patch/Support.rs"]
pub mod Support;
#[path = "Patch/Fn.rs"]
pub mod Fn;
#[path = "Patch/Refusal.rs"]
pub mod Refusal;
