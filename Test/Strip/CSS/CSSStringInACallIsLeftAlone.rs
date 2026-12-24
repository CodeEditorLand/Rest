use LibraryRest::Strip;

use crate::Support::Found::Fn as Found;
use crate::Support::Missing::Fn as Missing;

/// A `.css` string inside a call is left `None`.
#[test]
pub fn Fn() {
	assert_eq!(
		Strip::CSS::Fn("load('./a.css');\n", "Module.js")
			.expect("the module parses"),
		None
	);
}
