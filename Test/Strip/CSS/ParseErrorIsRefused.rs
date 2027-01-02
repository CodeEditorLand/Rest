//! # Test::Strip::CSS::ParseErrorIsRefused: a parse error is returned as `Err`

/// A parse error is returned as `Err`.
#[test]
pub fn Fn() {
	assert!(Strip::CSS::Fn("import {", "Module.js").is_err());
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
