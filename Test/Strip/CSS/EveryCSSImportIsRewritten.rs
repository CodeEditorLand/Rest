//! # Test::Strip::CSS::EveryCSSImportIsRewritten: every side-effect CSS import is rewritten, leaving other statements

/// Every side-effect CSS import is rewritten, leaving other statements.
#[test]
pub fn Fn() {
	assert_eq!(
		Strip::CSS::Fn(
			"import './a.css';\nimport './b.css';\nconst X = 1;\n",
			"Module.js",
		)
		.expect("the module parses"),
		Some(
			concat!(
				"window._LOAD_CSS_WORKER?.(new \
				 URL(\"./a.css\", import.meta.url).pathname);\n",
				"window._LOAD_CSS_WORKER?.(new \
				 URL(\"./b.css\", import.meta.url).pathname);\n",
				"const X = 1;\n",
			)
			.to_string()
		)
	);
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
