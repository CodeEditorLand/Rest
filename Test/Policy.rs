//! # Test::Policy: a trust boundary needs a grant, not a string
//!
//! ## What this is
//!
//! `Policy::Review` and `Policy::Permit` over the five sensitive operations, an
//! ordinary one, an unclassified one, and grants that do and do not match.
//!
//! ## Why it exists
//!
//! The failure this prevents is a migration: porting every transform uniformly
//! would carry a sandbox removal or a CSP relaxation forward as though it were
//! a compatibility fix. The previous guard accepted any non-empty string as a
//! policy, so a typo authorised a boundary change;
//! `AMismatchedGrantAuthorisesNothing` is that hole closed.
//!
//! ## What it refuses
//!
//! - A blanket refusal that also blocks ordinary work: an ordinary operation is
//!   asserted to be allowed.
//! - An unknown operation acquiring authority by being unknown.
//! - A grant for another operation, or one with an empty target or scope.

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

use Rest::Policy;

#[test]
fn EverySensitiveOperationIsRefused() {
	let Names = Policy::Sensitive();

	assert_eq!(Names.len(), 5);

	for Each in &Names {
		assert_eq!(Policy::Review(Each), Policy::Decision::Refuse, "{}", Each);
	}
}

#[test]
fn OrdinaryOperationIsAllowed() {
	assert_eq!(Policy::Review("Replace"), Policy::Decision::Allow);
}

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

#[test]
fn NoGrantDoesNotPermit() {
	assert_eq!(
		Policy::Permit("StripWebviewIframeSandbox", &[]),
		Policy::Decision::Refuse
	);
}

#[test]
fn OrdinaryOperationNeedsNoGrant() {
	assert_eq!(Policy::Permit("Replace", &[]), Policy::Decision::Allow);
}
