//! # Test::Hoist: declarations move, their bytes do not change
//!
//! ## Contract
//!
//! - Suite over `Hoist::Fn::Fn(<Text>) -> Result<Outcome, _>`: a top-level
//!   function declaration moves ahead of a call with the marker prepended, its
//!   text is preserved byte for byte, two declarations keep their order, a
//!   nested declaration stays in place, a module without a declaration reports
//!   `Absent`, a second hoist reports `AlreadyPresent`, and a parse error is
//!   returned as `Err`.
//! - Refuses to move a nested declaration to the top level (mechanism:
//!   `NestedDeclarationStaysPut`).
//! - Refuses a second hoist that duplicates declarations (mechanism:
//!   `Outcome::AlreadyPresent`).
//!
//! ## Limits
//!
//! - Tests function declarations only; other declaration kinds are not
//!   exercised here.
//! - Compares declaration text and ordering, not the full output formatting.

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

#[path = "Hoist/DeclarationMovesToTheFront.rs"]
pub mod DeclarationMovesToTheFront;
#[path = "Hoist/DeclarationTextIsPreserved.rs"]
pub mod DeclarationTextIsPreserved;
#[path = "Hoist/TwoDeclarationsKeepTheirOrder.rs"]
pub mod TwoDeclarationsKeepTheirOrder;
#[path = "Hoist/NestedDeclarationStaysPut.rs"]
pub mod NestedDeclarationStaysPut;
#[path = "Hoist/ModuleWithoutDeclarationIsAbsent.rs"]
pub mod ModuleWithoutDeclarationIsAbsent;
#[path = "Hoist/SecondHoistIsAlreadyPresent.rs"]
pub mod SecondHoistIsAlreadyPresent;
#[path = "Hoist/ParseErrorIsRefused.rs"]
pub mod ParseErrorIsRefused;
