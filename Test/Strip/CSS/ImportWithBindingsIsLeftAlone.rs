//! # Test::Strip::CSS::ImportWithBindingsIsLeftAlone: a CSS import with bindings is left `None`

/// A CSS import with bindings is left `None`.
#[test]
pub fn Fn() {
	assert_eq!(
		Strip::CSS::Fn("import * as Styles from './a.css';\n", "Module.js")
			.expect("the module parses"),
		None
	);
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
