//! # Test::Pipeline: one tree, every moved family, one run
//!
//! ## Contract
//!
//! - Suite over `Apply::Configured(<Root>, <Policy>)`: one fixture tree with a
//!   disabled contribution, a substituted service, a CSS import, a dangling
//!   source map, a package-path module, a composed module, a bundled module,
//!   the desktop barrel, the icons stylesheet, the output-folder anchor and an
//!   unowned file is realised in one pass.
//! - `MUST` report ten written modules and leave each written module with the
//!   bytes its family produces (mechanism: `assert_eq!` on the read-back text).
//! - `MUST` make a second run write nothing and report eight unchanged
//!   (mechanism: `Report::Written` / `Report::Unchanged`).
//!
//! ## Limits
//!
//! - Uses one synthetic tree and one selected contract; other contracts and
//!   real upstream modules are not exercised.
//! - Does not assert which eight modules the second run counts as unchanged.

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

#[path = "Pipeline/Support.rs"]
pub mod Support;
#[path = "Pipeline/EveryFamilyIsReachedInOnePass.rs"]
pub mod EveryFamilyIsReachedInOnePass;
#[path = "Pipeline/SecondRunWritesNothing.rs"]
pub mod SecondRunWritesNothing;
