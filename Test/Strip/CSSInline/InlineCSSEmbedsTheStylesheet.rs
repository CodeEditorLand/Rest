//! # Test::Strip::CSSInline::InlineCSSEmbedsTheStylesheet: a found stylesheet is embedded in a `style` element instead of the loader

/// A found stylesheet is embedded in a `style` element instead of the loader.
#[test]
pub fn Fn() {
	let Outcome =
		Strip::CSSInline::Fn("import './a.css';\n", "Module.js", &Found)
			.expect("the module parses")
			.expect("the import is present");

	assert!(Outcome.contains("document.createElement(\"style\")"));

	assert!(Outcome.contains("\"body { color: red; }\\n\""));

	assert!(!Outcome.contains("_LOAD_CSS_WORKER"));
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
