//! # Test::Strip::CSS::SideEffectCSSImportBecomesALoaderCall: a side-effect CSS import becomes the loader call

/// A side-effect CSS import becomes the loader call.
#[test]
pub fn Fn() {
	assert_eq!(
		Strip::CSS::Fn("import './a.css';\n", "Module.js")
			.expect("the module parses"),
		Some(
			"window._LOAD_CSS_WORKER?.(new \
			 URL(\"./a.css\", import.meta.url).pathname);\n"
				.to_string()
		)
	);
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
