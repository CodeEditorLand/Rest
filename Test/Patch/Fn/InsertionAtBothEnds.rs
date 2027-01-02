//! # Test::Patch::Fn::InsertionAtBothEnds: two empty spans insert at the start and the end of the text

/// Two empty spans insert at the start and the end of the text.
#[test]
pub fn Fn() {
	assert_eq!(
		Patch::Fn::Fn(
			&"body",
			&[Replace(0, 0, "", "head;"), Replace(4, 4, "", ";tail")],
		),
		Ok("head;body;tail".to_string())
	);
}

use Syntactic::Text::Patch;

use crate::Support::Replace::Fn as Replace;
