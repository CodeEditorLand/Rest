//! # Test::PromptLocations: the upstream prompt folders reflected with origins
//!
//! ## Contract
//!
//! - `Fact::Upstream::PromptLocations::Fn(<Text>, <Program>, <Relative>)` over
//!   the pinned `promptFileLocations.ts` returns the folder constants and the
//!   `DEFAULT_*` array rows, each with its `Origin`
//!   (`<file>#<Family>.<Name>`).
//! - `MUST` resolve `export const` declarations (not only bare `const`),
//!   constant identifiers and `'~/' + CONST` concatenation.
//!
//! ## Limits
//!
//! - Reads the pinned upstream file only; asserts representative rows, not the
//!   full table.
//!
//! Because: the collector once returned an empty table because every
//! declaration in the upstream file is exported; this test pins the resolution.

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

#[path = "PromptLocations/UpstreamPromptFoldersAreReflected.rs"]
pub mod UpstreamPromptFoldersAreReflected;
