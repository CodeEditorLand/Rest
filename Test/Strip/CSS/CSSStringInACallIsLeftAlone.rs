//! # Test::Strip::CSS::CSSStringInACallIsLeftAlone: a `.css` string inside a call is left `None`

/// A `.css` string inside a call is left `None`.
#[test]
pub fn Fn() {
	assert_eq!(
		Strip::CSS::Fn("load('./a.css');\n", "Module.js")
			.expect("the module parses"),
		None
	);
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
