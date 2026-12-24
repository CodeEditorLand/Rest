//! # Test::ExtensionPoint: the extracted names match the committed registry
//!
//! ## Contract
//!
//! - Suite over `Prerequisite::ExtensionPoint::Read::Fn(<Root>/src/vs)`: the
//!   extracted names equal the committed `extensionPoints.json` names and
//!   `Unresolved` is zero.
//! - `MUST NOT` compare against a list this code produced: the expectation is
//!   read from the committed file (mechanism: `read_to_string` of the
//!   repository file).
//! - Refuses a silent partial pass: the unresolved count is reported in the
//!   failure message and asserted separately (mechanism: `assert_eq`).
//!
//! ## Limits
//!
//! - Depends on the pinned Editor tree and the committed
//!   `extensionPoints.json`.
//! - Parses the committed file by splitting on quotes, so its shape is assumed
//!   to be a JSON array of strings.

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

#[path = "ExtensionPoint/Support.rs"]
pub mod Support;
#[path = "ExtensionPoint/ExtractsTheCommittedNames.rs"]
pub mod ExtractsTheCommittedNames;
