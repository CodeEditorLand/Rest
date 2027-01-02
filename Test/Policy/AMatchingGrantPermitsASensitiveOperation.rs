//! # Test::Policy::AMatchingGrantPermitsASensitiveOperation: a grant naming the operation with a non-empty target and scope permits it

/// A grant naming the operation with a non-empty target and scope permits it.
#[test]
pub fn Fn() {
	assert_eq!(
		Policy::Permit::Fn(
			"RewriteWebviewShellCSP",
			&[Policy::Grant::PolicyGrant {
				Operation: "RewriteWebviewShellCSP",

				Target: "webview-shell",

				Scope: "product.security.webview-csp",
			}]
		),
		Policy::Decision::PolicyDecisionEnum::Allow
	);
}

use LibraryRest::Policy;
