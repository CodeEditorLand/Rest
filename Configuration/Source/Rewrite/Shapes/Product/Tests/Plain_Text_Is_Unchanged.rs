//! # Rewrite::Shapes::Product::Tests::Plain_Text_Is_Unchanged: a text with no identity string is unchanged

/// A text with no identity string is unchanged.
#[test]
fn Plain_Text_Is_Unchanged() {
	assert_eq!(Apply("export const x = 1;"), None);
}

use crate::Rewrite::Shapes::Product::Apply::Fn as Apply;
