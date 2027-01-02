//! # Test::Strip::CSSInline::QuotesInTheStylesheetAreEscaped: quotes in the embedded stylesheet are escaped in the emitted string

/// Quotes in the embedded stylesheet are escaped in the emitted string.
#[test]
pub fn Fn() {
	assert!(
		Strip::CSSInline::Fn(
			"import './a.css';\n",
			"Module.js",
			&(|_: &str| Some("a::after { content: \"x\"; }".to_string()))
		)
		.expect("the module parses")
		.expect("the import is present")
		.contains("\\\"x\\\"")
	);
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
