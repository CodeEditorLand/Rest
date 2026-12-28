/// A grant with a blank target authorises nothing.
#[test]
pub fn Fn() {

	assert_eq!(
		Policy::Permit::Fn(
			"RewriteWebviewShellCSP",

			&[Policy::Grant::Struct {
				Operation:"RewriteWebviewShellCSP",

				Target:"  ",

				Scope:"product.security.webview-csp",
			}]
		),

		Policy::Decision::Enum::Refuse
	);
}

use LibraryRest::Policy;
