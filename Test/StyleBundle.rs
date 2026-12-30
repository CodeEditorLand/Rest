//! # Test::StyleBundle: imports are followed and deduplicated
//!
//! ## Contract
//!
//! - `FollowsImportsAndEmitsEachPartOnce`: `Bundle::Fn(<Entry>, false,
//!   <Targets>)` over a fixture tree with a shared sheet imported directly and
//!   through a part yields `Ok` code containing `.Shared` exactly once and both
//!   `.Part` and `.Entry`.
//! - `MUST` count occurrences rather than check presence, so a duplicated
//!   shared sheet fails the assertion (mechanism:
//!   `matches(".Shared").count()`).
//! - Refuses a fixture in the working tree: the fixtures are written through
//!   the shared `TestSupport::Scratch::Dir` owner under the OS temporary
//!   directory and removed through `TestSupport::Scratch::Clean` at the end.
//! - Refuses a silent bundle failure: a `Bundle::Fn` error fails the test with
//!   its message (mechanism: `expect`).
//!
//! ## Limits
//!
//! - Removes the fixture directory only on the success path; a panicking
//!   assertion leaves it under the system temporary directory.
//! - Tests one `@import` graph with `Minify` false and `Targets::default()`;
//!   missing imports, minification and target options are not exercised.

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

#[path = "StyleBundle/Support.rs"]
pub mod Support;
#[path = "StyleBundle/FollowsImportsAndEmitsEachPartOnce.rs"]
pub mod FollowsImportsAndEmitsEachPartOnce;
