//! # Test::Codegen: OXC alone, without Rest's pipeline
//!
//! ## Contract
//!
//! - `GeneratesExtHostTypesWithoutTheTransform`: parses `extHostTypes.ts` with
//!   OXC and generates it directly, asserting the parse has no errors and the
//!   generated code exceeds 1,000 bytes.
//! - `GeneratesExtHostTypesWithTheTransform`: runs the same parse through
//!   `LibraryRest::Compiler::Stage::Transform::Fn` with the default compiler
//!   config while keeping the program borrowed, then generates it with OXC.
//! - Refuses a silent skip: a missing input file fails the test (mechanism:
//!   `expect`).
//!
//! ## Limits
//!
//! - Runs only on `extHostTypes.ts`; it does not run `actions.ts` or any other
//!   upstream module.
//! - Asserts only that the module parses, transforms and generates more than
//!   1,000 bytes; it does not compare the generated text.
//! - The two probes narrow a corrupted-AST report to OXC, the transform or the
//!   `Program<'_>` -> `Program<'static>` transmute; they do not fix it.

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

#[path = "Codegen/Support.rs"]
pub mod Support;
#[path = "Codegen/GeneratesExtHostTypesWithoutTheTransform.rs"]
pub mod GeneratesExtHostTypesWithoutTheTransform;
#[path = "Codegen/GeneratesExtHostTypesWithTheTransform.rs"]
pub mod GeneratesExtHostTypesWithTheTransform;
