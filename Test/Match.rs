//! # Test::Match: generic matcher against the hand collector
//!
//! ## Contract
//!
//! - Suite over `Fact::Analysis::Match::Entry::From` and `From_With` against the specific
//!   collectors (`Commands`, `Channels`, `Proxies`, `Services`) and the generic
//!   `Match` rows (`ExtensionPoints`, `Menus`, `Keybindings`) on parsed
//!   TypeScript fixtures.
//! - `MUST` make the generic matcher and the hand collector agree on the same
//!   fixture: the same key, id or service (mechanism: `assert_eq!` on both
//!   results).
//! - `MUST` resolve a channel id through a file-local const, a local object
//!   const, a string-valued enum member and an external enum table (mechanism:
//!   `Channels::From` / `From_With`).
//! - `MUST NOT` emit a hit with an empty key for a malformed, template, numeric
//!   or unicode argument (mechanism: `Hit.Key` assertion).
//! - `MUST` keep only declaration shapes in `Fact::Analysis::Mine`: a callee with a
//!   string or object argument and a name that is not noise (mechanism:
//!   `Mine::From`).
//!
//! ## Limits
//!
//! - Fixtures are synthetic TypeScript snippets parsed with OXC; no upstream
//!   module is scanned.
//! - The collectors are compared on one fixture each; the suite does not
//!   enumerate every `FactKind`.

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

/// Rest's local lexeme, included so the `R!` macro is in scope.
#[macro_use]
#[path = "../Configuration/Source/Template.rs"]
mod Template;


#[path = "Match/Collectors.rs"]
pub mod Collectors;
#[path = "Match/Matchers.rs"]
pub mod Matchers;
