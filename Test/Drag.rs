//! # Test::Drag: the `-webkit-app-region` selectors come from the tree's CSS
//!
//! ## Contract
//!
//! - Suite over `Rewrite::Shapes::Drag::Extract::Fn`: collects the selector
//!   text of every style rule declaring `-webkit-app-region: drag` or
//!   `no-drag`, including rules nested in at-rules, deduplicated; ignores rules
//!   without the declaration and a sheet that does not parse.
//! - `Values` renders both lists as JSON under the two placeholder names
//!   `Rewrite::Shapes::Program` substitutes.
//!
//! ## Limits
//!
//! - Uses a synthetic CSS tree in a temp directory, not the pinned tree.
//! - Asserts lightningcss's selector serialization, not the source spelling.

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

#[path = "Drag/Support.rs"]
pub mod Support;
#[path = "Drag/ExtractCollectsDragAndNoDragSelectors.rs"]
pub mod ExtractCollectsDragAndNoDragSelectors;
#[path = "Drag/ExtractIgnoresASheetWithoutTheDeclaration.rs"]
pub mod ExtractIgnoresASheetWithoutTheDeclaration;
#[path = "Drag/ValuesRenderBothListsAsJSON.rs"]
pub mod ValuesRenderBothListsAsJSON;
