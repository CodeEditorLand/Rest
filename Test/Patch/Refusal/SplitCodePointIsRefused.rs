//! # Test::Patch::Refusal::SplitCodePointIsRefused: a span that splits a multi-byte code point is refused as `Boundary`

/// A span that splits a multi-byte code point is refused as `Boundary`.
#[test]
pub fn Fn() {
	// `é` is two bytes; offset 1 is inside the code point.

	assert_eq!(
		Patch::Fn::Fn(&"é", &[Replace(0, 1, "é", "e")]),
		Err(Patch::Refusal::PatchRefusal::Boundary)
	);
}

use Syntactic::Text::Patch;

use crate::Support::Replace::Fn as Replace;
