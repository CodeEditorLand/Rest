//! # Test::Strip::SourceMap::CommentOnlyModuleBecomesOneNewline: a comment-only module becomes a single newline

/// A comment-only module becomes a single newline.
#[test]
pub fn Fn() {
	assert_eq!(
		Strip::SourceMap::Fn("//# sourceMappingURL=main.js.map\n", false),
		Some("\n".to_string())
	);
}

use LibraryRest::Strip;

use crate::Support::{Found::Fn as Found, Missing::Fn as Missing};
