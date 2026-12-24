//! # Test::Prerequisite: the generated registry matches the committed one
//!
//! ## Contract
//!
//! - Suite over `Prerequisite::Proposal::Fn(<Directory>, "\n")`: regenerates
//!   `extensionsApiProposals.ts` from the vendored editor's proposal
//!   declarations and compares it with the committed file.
//! - `MUST` normalise CRLF in the committed file before comparing, so a
//!   line-ending difference is not a content difference (mechanism:
//!   `replace("\r\n", "\n")`).
//! - `MUST` fail when the declarations directory is absent rather than read it
//!   as an empty registry (mechanism: `assert!` on `Directory.is_dir()`).
//!
//! ## Limits
//!
//! - Depends on the vendored tree at
//!   `../../Dependency/Microsoft/Dependency/Editor`.
//! - Compares one generated file only; other prerequisite outputs are not
//!   checked.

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

#[path = "Prerequisite/Support.rs"]
pub mod Support;
#[path = "Prerequisite/RegeneratesTheCommittedRegistry.rs"]
pub mod RegeneratesTheCommittedRegistry;
