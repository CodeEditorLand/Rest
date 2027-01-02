//! # Test::Strip::Support::Found: a reader that finds one stylesheet

/// A reader that finds one stylesheet.
pub fn Fn(_Specifier: &str) -> Option<String> {
	Some("body { color: red; }\n".to_string())
}

use LibraryRest::Strip;

use crate::Support::Missing::Fn as Missing;
