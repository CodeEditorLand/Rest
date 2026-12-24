//! # Test::Plan: order is a consequence of declared effects
//!
//! ## Contract
//!
//! - Suite over `Plan::Fn::Fn(<Passes>) -> Result<Vec<Vec<String>>, Refusal>`:
//!   independent passes share a wave, a declared `After` edge splits waves, a
//!   declared order resolves a write conflict, and the same input plans the
//!   same waves.
//! - `MUST` refuse a duplicate identity as `Duplicate(<Identity>)`, a missing
//!   predecessor as `MissingPredecessor { Pass, Predecessor }`, a cycle as
//!   `Cycle(<Identities>)` and an unordered write conflict as
//!   `UnorderedConflict { Left, Right, Resources }` (mechanism:
//!   `Result`/`match`).
//! - `MUST` compare waves as sets of identities, so a deterministic reorder
//!   inside a wave still passes and a dropped pass fails (mechanism: `Wave` /
//!   `Names`).
//!
//! ## Limits
//!
//! - Uses synthetic pass sets with resource names only; no real module or
//!   resource is touched.
//! - Does not assert the order of identities inside a wave, only set
//!   membership.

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


#[path = "Plan/Support.rs"]
pub mod Support;
#[path = "Plan/Conflicts.rs"]
pub mod Conflicts;
#[path = "Plan/Fn.rs"]
pub mod Fn;
#[path = "Plan/Refusal.rs"]
pub mod Refusal;
