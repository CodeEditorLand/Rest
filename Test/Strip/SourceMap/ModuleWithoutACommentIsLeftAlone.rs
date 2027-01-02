//! # Test::Strip::SourceMap::ModuleWithoutACommentIsLeftAlone: a module with no source-map comment is `None`

/// A module with no source-map comment is `None`.
#[test]
pub fn Fn() {
	assert_eq!(Strip::SourceMap::Fn("code();\n", false), None);
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
