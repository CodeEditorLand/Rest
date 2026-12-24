//! # Test::Style: the CSS provider compiles what it claims to
//!
//! ## Contract
//!
//! - Suite over `Style::Compile::Fn(<Text>, <Minify>, <Targets>)`: the same
//!   nested stylesheet compiles three ways - a modern target keeps the nesting,
//!   a target including `Features::Nesting` lowers it to `.Outer .Inner`, and
//!   minification on the older target emits no newline and fewer bytes.
//! - `MUST` honour `Targets`: the modern and older outputs differ on the same
//!   input (mechanism: `Targets::include`).
//! - `MUST` keep minification a separate axis from target lowering (mechanism:
//!   `Compile::Fn` third argument).
//!
//! ## Limits
//!
//! - Compiles one nested stylesheet; no other CSS feature or syntax is
//!   exercised.
//! - Does not assert the source map, which `Style::Compile` always reports as
//!   `None`.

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

#[path = "Style/Support.rs"]
pub mod Support;
#[path = "Style/LowersNestingForATargetThatNeedsIt.rs"]
pub mod LowersNestingForATargetThatNeedsIt;
