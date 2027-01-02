//! # Test::Strip::CSS::JavaScriptImportIsLeftAlone: a JavaScript import is left `None`

/// A JavaScript import is left `None`.
#[test]
pub fn Fn() {
	assert_eq!(
		Strip::CSS::Fn("import './a.js';\n", "Module.js")
			.expect("the module parses"),
		None
	);
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
