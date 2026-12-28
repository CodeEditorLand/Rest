/// A grant for another operation authorises nothing.
#[test]
pub fn Fn() {

	assert_eq!(
		Policy::Permit::Fn(
			"RewriteWebviewShellCSP",

			&[Policy::Grant::Struct {
				Operation:"StripWebviewIframeSandbox",

				Target:"webview-shell",

				Scope:"product.security.webview-sandbox",
			}]
		),

		Policy::Decision::Enum::Refuse
	);
}

use LibraryRest::Policy;
