//! # Test::Explore: the generated exploration arms and the committed projection
//!
//! ## Contract
//!
//! - Suite over `Reach::Explore::Classify::Is_Builtin`, `Context_Of` and
//!   `Topic_Seed`: the macro-generated arms classify the named builtins,
//!   contexts and topics, and `Topics` holds eleven entries.
//! - Suite over `Reach::Explore::Output::Fn(&Layout::Default::Fn(),
//!   <Entries>)`: the exploration runs over the pinned source with the
//!   product's entry set and returns `Ok` without rewriting the committed
//!   projection.
//! - Suite over `Reach::Explore::Output::Render`: the rendered exploration
//!   equals the committed `Explore.md` (mechanism:
//!   `Projective::File::Gate::Fn`).
//! - Refuses a guess: every assertion is a named classification or the `Ok` of
//!   the real walk (mechanism: `assert` / `expect`).
//!
//! ## Limits
//!
//! - Depends on the pinned source tree and the committed `Explore.md`; either
//!   changing makes the suite fail until re-rendered.
//! - Asserts selected arms and topics, not every generated arm.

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

#[path = "Explore/TheGeneratedMatchArmsClassifyBuiltinsContextsAndTopics.rs"]
pub mod TheGeneratedMatchArmsClassifyBuiltinsContextsAndTopics;
#[path = "Explore/TheExplorationRunsOverTheDefaultLayout.rs"]
pub mod TheExplorationRunsOverTheDefaultLayout;
#[path = "Explore/TheCommittedExploreProjectionIsCurrent.rs"]
pub mod TheCommittedExploreProjectionIsCurrent;
