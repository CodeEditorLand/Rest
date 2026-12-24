//! # Test::Policy: a trust boundary needs a grant, not a string
//!
//! ## Contract
//!
//! - Suite over `Policy::Review` and `Policy::Permit`: the five sensitive
//!   operations are refused by `Review`, an ordinary operation is allowed, an
//!   unknown operation is `Unknown` and `Permit` refuses it, and an ordinary
//!   operation needs no grant.
//! - `MUST` allow a sensitive operation only with a grant whose `Operation`
//!   matches and whose `Target` and `Scope` are non-empty (mechanism:
//!   `Policy::Permit` `match`).
//! - `MUST NOT` let a grant for another operation, a blank target or an empty
//!   grant list authorise anything (mechanism: `Decision::Refuse`).
//!
//! ## Limits
//!
//! - Uses the five declared sensitive names and one ordinary name; other
//!   operation spellings are not exercised.
//! - Does not test a blank `Scope`, only a blank `Target`.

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

#[path = "Policy/EverySensitiveOperationIsRefused.rs"]
pub mod EverySensitiveOperationIsRefused;
#[path = "Policy/OrdinaryOperationIsAllowed.rs"]
pub mod OrdinaryOperationIsAllowed;
#[path = "Policy/UnknownOperationIsNotClassified.rs"]
pub mod UnknownOperationIsNotClassified;
#[path = "Policy/AMatchingGrantPermitsASensitiveOperation.rs"]
pub mod AMatchingGrantPermitsASensitiveOperation;
#[path = "Policy/AMismatchedGrantAuthorisesNothing.rs"]
pub mod AMismatchedGrantAuthorisesNothing;
#[path = "Policy/AGrantWithoutTargetOrScopeAuthorisesNothing.rs"]
pub mod AGrantWithoutTargetOrScopeAuthorisesNothing;
#[path = "Policy/NoGrantDoesNotPermit.rs"]
pub mod NoGrantDoesNotPermit;
#[path = "Policy/OrdinaryOperationNeedsNoGrant.rs"]
pub mod OrdinaryOperationNeedsNoGrant;
