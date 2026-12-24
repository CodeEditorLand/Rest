//! # Test::Assembly: Element assembly declaration test
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly_Test!(Rest, "Rest")`: expands the test
//!   that `LibraryRest::Assembly::Graph` folds and validates, and that `Check`
//!   passes with every material carrying an address.
//! - Refuses a graph that fails to fold or a material without an address
//!   (mechanism: the macro-generated assertions).
//!
//! ## Limits
//!
//! - Declaration-only test: covers the assembly declaration, not Rest's
//!   compiler behaviour; other suites own the runtime paths.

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

Compositional::Element_Assembly_Test!(Rest, "Rest");

use LibraryRest as Rest;
