//! # Test::Strip::CSSInline::MissingStylesheetFallsBackToTheLoader: a missing stylesheet falls back to the loader call

/// A missing stylesheet falls back to the loader call.
#[test]
pub fn Fn() {
	assert!(
		Strip::CSSInline::Fn("import './a.css';\n", "Module.js", &Missing)
			.expect("the module parses")
			.expect("the import is present")
			.contains(
				"window._LOAD_CSS_WORKER?.(new \
				 URL(\"./a.css\", import.meta.url).pathname);"
			)
	);
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
