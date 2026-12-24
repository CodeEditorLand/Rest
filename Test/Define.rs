//! # Test::Define: a rule folds an import to a literal and prunes the branch
//!
//! ## Contract
//!
//! - Suite over `Define::Fn(<Text>, <Module>, &[Rule]) ->
//!   Result<Option<String>, _>`: an imported export or a member/global rule is
//!   replaced by its literal, the dead branch is dropped, an object shorthand
//!   becomes a keyed property, a false `if` without `else` becomes `;`, and a
//!   shadowed local or a module no rule names is left alone.
//! - Suite over `Define::Rules(<Path>, <Variant>)`: reads freeze rows from a
//!   redb store into rules scoped to the requested variant.
//! - `MUST NOT` rewrite a shadowed local or an export specifier (mechanism:
//!   scope-aware AST walk and the kept-import rule).
//! - Refuses a second run as `Ok(None)` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Fixtures are synthetic freeze rows written to temporary redb files named
//!   by process id and removed at the end.
//! - Most assertions compare emitted fragments with `contains`, not the whole
//!   output text.
//!
//! Because: the fold locks build-time platform, product and folder constants
//! into the emitted module.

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


#[path = "Define/Support.rs"]
pub mod Support;
#[path = "Define/Fn.rs"]
pub mod Fn;
#[path = "Define/Folding.rs"]
pub mod Folding;
#[path = "Define/Rewriting.rs"]
pub mod Rewriting;
#[path = "Define/Rules.rs"]
pub mod Rules;
