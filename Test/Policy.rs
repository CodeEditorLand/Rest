//! # Test::Policy: a trust boundary is never an ordinary mutation
//!
//! ## What this is
//!
//! `Policy::Review` and `Policy::Permit` over the five sensitive operations,
//! an ordinary one, and a caller that names a policy.
//!
//! ## Why it exists
//!
//! The failure this prevents is a migration: porting every transform uniformly
//! would carry a sandbox removal or a CSP relaxation forward as though it were
//! a compatibility fix. A default of `Allow` here would make that the silent
//! outcome, so every sensitive name is asserted to be refused.
//!
//! ## What it refuses
//!
//! - A blanket refusal that also blocks ordinary work: an ordinary operation is
//!   asserted to be allowed.
//! - An empty policy counting as permission.

use Library::Policy;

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
	assert_eq!(Policy::Review("ReplaceSearchService"), Policy::Decision::Allow);
}

#[test]
fn ANamedPolicyPermitsASensitiveOperation() {
	assert_eq!(
		Policy::Permit(
			"RewriteWebviewShellCSP",
			Some("product.security.webview-csp"),
		),
		Policy::Decision::Allow
	);
}

#[test]
fn AnAbsentOrEmptyPolicyDoesNotPermit() {
	assert_eq!(
		Policy::Permit("StripWebviewIframeSandbox", None),
		Policy::Decision::Refuse
	);

	assert_eq!(
		Policy::Permit("StripWebviewIframeSandbox", Some("   ")),
		Policy::Decision::Refuse
	);
}

#[test]
fn OrdinaryOperationNeedsNoPolicy() {
	assert_eq!(
		Policy::Permit("ReplaceSearchService", None),
		Policy::Decision::Allow
	);
}
