//! # Strip::SourceMap::Tests: the existing line-comment behaviour is unchanged: a dangling line comment is removed with its line and a comment-only module becomes one newline

use super::Fn;

/// The existing line-comment behaviour is unchanged: a dangling line comment
/// is removed with its line and a comment-only module becomes one newline.
#[test]
fn dangling_line_comment_is_removed_as_before() {
	assert_eq!(
		Fn("code();\n//# sourceMappingURL=main.js.map\n", false),
		Some("code();\n".to_string())
	);

	assert_eq!(
		Fn("//# sourceMappingURL=main.js.map\n", false),
		Some("\n".to_string())
	);

	assert_eq!(Fn("code();\n", false), None);

	assert_eq!(Fn("code();\n//# sourceMappingURL=main.js.map\n", true), None);
}

/// An indented trailing comment is still the module's source-map comment.
#[test]
fn indented_line_comment_is_removed() {
	assert_eq!(
		Fn("code();\n\t//# sourceMappingURL=main.js.map\n", false),
		Some("code();\n".to_string())
	);
}

/// The block-comment spelling is recognised when it is the trailing comment.
#[test]
fn trailing_block_comment_is_removed() {
	assert_eq!(
		Fn("code();\n/*# sourceMappingURL=main.js.map */\n", false),
		Some("code();\n".to_string())
	);

	assert_eq!(
		Fn("code();\n  /*@ sourceMappingURL=main.js.map */  \r\n", false),
		Some("code();\n".to_string())
	);
}

/// A source-map-looking comment followed by code is not the trailing comment
/// and is left alone.
#[test]
fn a_comment_followed_by_code_is_left_alone() {
	assert_eq!(
		Fn("/*# sourceMappingURL=main.js.map */\ncode();\n", false),
		None
	);
}
