//! # Test::Realize: one module, one owner, one answer
//!
//! ## Contract
//!
//! - Suite over `Realize::Fn(<Module>, <Text>, <Context>) -> Outcome`: a
//!   disabled module becomes inert, a substituted module becomes a re-export, a
//!   CSS import becomes a loader call, a dangling source map is removed,
//!   package paths are rewritten, the desktop barrel becomes a loader, a static
//!   block self-reference becomes `this`, compatible operations compose on one
//!   module, and an unowned module is `NotOwned`.
//! - `MUST` refuse a workbench module without its loader construction as
//!   `Refused(<Reason>)` naming the base URL (mechanism: `Outcome::Refused`).
//! - `MUST` keep a bundled product's static CSS imports `NotOwned` and its
//!   barrel `Unchanged` (mechanism: `Context::Bundled`).
//! - `MUST` let the selected service list decide substitution, not the
//!   contract's module path (mechanism: `Context::Services`).
//! - `MUST` continue past an already-satisfied operation to a later one
//!   (mechanism: `Outcome::Realized`).
//!
//! ## Limits
//!
//! - Uses synthetic module text and `Configure::Witness::Fn`, `Disable::Witness`
//!   and `Sequential::Witness`; no real upstream module is realised.
//! - `MapExists` is false in every context this suite builds.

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


pub mod Support;
pub mod Compose;
pub mod Disable;
pub mod Replace;
pub mod Sequential;
pub mod StaticBlock;
pub mod Strip;
pub mod Substitute;

pub mod Outcome;
