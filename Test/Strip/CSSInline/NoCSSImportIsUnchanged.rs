//! # Test::Strip::CSSInline::NoCSSImportIsUnchanged: a module with no CSS import is `None`

/// A module with no CSS import is `None`.
#[test]
pub fn Fn() {
	assert_eq!(
		Strip::CSSInline::Fn("const a = 1;\n", "Module.js", &Found)
			.expect("the module parses"),
		None
	);
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
