//! # Test::Policy::AGrantWithoutTargetOrScopeAuthorisesNothing: a grant with a blank target authorises nothing

/// A grant with a blank target authorises nothing.
#[test]
pub fn Fn() {
	assert_eq!(
		Policy::Permit::Fn(
			"RewriteWebviewShellCSP",
			&[Policy::Grant::PolicyGrant {
				Operation: "RewriteWebviewShellCSP",

				Target: "  ",

				Scope: "product.security.webview-csp",
			}]
		),
		Policy::Decision::PolicyDecisionEnum::Refuse
	);
}

use LibraryRest::Policy;
