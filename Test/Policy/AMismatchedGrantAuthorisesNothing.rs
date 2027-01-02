//! # Test::Policy::AMismatchedGrantAuthorisesNothing: a grant for another operation authorises nothing

/// A grant for another operation authorises nothing.
#[test]
pub fn Fn() {
	assert_eq!(
		Policy::Permit::Fn(
			"RewriteWebviewShellCSP",
			&[Policy::Grant::PolicyGrant {
				Operation: "StripWebviewIframeSandbox",

				Target: "webview-shell",

				Scope: "product.security.webview-sandbox",
			}]
		),
		Policy::Decision::PolicyDecisionEnum::Refuse
	);
}

use LibraryRest::Policy;
