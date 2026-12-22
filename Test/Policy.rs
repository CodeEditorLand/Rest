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

use LibraryRest::Policy;

/// Every operation `Policy::Sensitive` names is refused by `Review`.
#[test]
fn EverySensitiveOperationIsRefused() {
	let Names = Policy::Sensitive();

	assert_eq!(Names.len(), 5);

	for Each in &Names {
		assert_eq!(Policy::Review(Each), Policy::Decision::Refuse, "{}", Each);
	}
}

/// An ordinary operation is allowed by `Review`.
#[test]
fn OrdinaryOperationIsAllowed() {
	assert_eq!(Policy::Review("Replace"), Policy::Decision::Allow);
}

/// An unclassified operation is `Unknown` to `Review` and refused by `Permit`.
#[test]
fn UnknownOperationIsNotClassified() {
	assert_eq!(
		Policy::Review("ReplaceSearchService"),
		Policy::Decision::Unknown
	);

	assert_eq!(
		Policy::Permit("ReplaceSearchService", &[]),
		Policy::Decision::Refuse,
		"an unclassified operation never acquires authority"
	);
}

/// A grant naming the operation with a non-empty target and scope permits it.
#[test]
fn AMatchingGrantPermitsASensitiveOperation() {
	assert_eq!(
		Policy::Permit(
			"RewriteWebviewShellCSP",
			&[Policy::Grant {
				Operation:"RewriteWebviewShellCSP",

				Target:"webview-shell",

				Scope:"product.security.webview-csp",
			}]
		),
		Policy::Decision::Allow
	);
}

/// A grant for another operation authorises nothing.
#[test]
fn AMismatchedGrantAuthorisesNothing() {
	assert_eq!(
		Policy::Permit(
			"RewriteWebviewShellCSP",
			&[Policy::Grant {
				Operation:"StripWebviewIframeSandbox",

				Target:"webview-shell",

				Scope:"product.security.webview-sandbox",
			}]
		),
		Policy::Decision::Refuse
	);
}

/// A grant with a blank target authorises nothing.
#[test]
fn AGrantWithoutTargetOrScopeAuthorisesNothing() {
	assert_eq!(
		Policy::Permit(
			"RewriteWebviewShellCSP",
			&[Policy::Grant {
				Operation:"RewriteWebviewShellCSP",

				Target:"  ",

				Scope:"product.security.webview-csp",
			}]
		),
		Policy::Decision::Refuse
	);
}

/// A sensitive operation with no grants is refused.
#[test]
fn NoGrantDoesNotPermit() {
	assert_eq!(
		Policy::Permit("StripWebviewIframeSandbox", &[]),
		Policy::Decision::Refuse
	);
}

/// An ordinary operation is allowed with no grants.
#[test]
fn OrdinaryOperationNeedsNoGrant() {
	assert_eq!(Policy::Permit("Replace", &[]), Policy::Decision::Allow);
}
