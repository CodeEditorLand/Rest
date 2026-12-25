//! # Test::Model: Rest's model projections equal the derivation
//!
//! ## Contract
//!
//! - Suite over `LibraryRest::Model::Plan` and
//!   `LibraryRest::Model::Receipt::Fn`: renders the `Services`, `Channels`,
//!   `Schemas`, `Proxies`, `Conditions`, `Commands`, `Extensions`,
//!   `Workarounds` and `Requirement` projections from `Target/Knowledge.redb`
//!   and gates each against its committed `Model/<Name>.md`.
//! - `MUST` leave every declared workaround's `Cause` resolved, keep no open
//!   workaround whose cause is closed, and make the workaround census agree
//!   with the rows (mechanism: `Store::Workflow::Workaround` checks).
//! - `MUST` satisfy every `Store::Build::Model::Check::Fn` requirement for the
//!   eight projections (mechanism: `assert_eq!` on `Status`).
//!
//! ## Limits
//!
//! - Returns early without asserting when `Target/Knowledge.redb` is absent.
//! - Rewrites `Model/*.md` only when `LAND_MODEL_WRITE` is set; the gate is the
//!   assertion.
//! - Reads the store as `"working-tree"`; no other revision is checked.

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

#[path = "Model/Support.rs"]
pub mod Support;
#[path = "Model/TheCommittedServicesProjectionIsCurrent.rs"]
pub mod TheCommittedServicesProjectionIsCurrent;
