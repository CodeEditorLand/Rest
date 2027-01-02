//! # Test::Patch::Refusal::TwoInsertionsAtOnePointAreRefused: two insertions at the same point are refused as `AmbiguousInsertion`

/// Two insertions at the same point are refused as `AmbiguousInsertion`.
#[test]
pub fn Fn() {
	assert_eq!(
		Patch::Fn::Fn(
			"body",
			&[Replace(2, 2, "", "A"), Replace(2, 2, "", "B")]
		),
		Err(Patch::Refusal::PatchRefusal::AmbiguousInsertion)
	);
}

use Syntactic::Text::Patch;

use crate::Support::Replace::Fn as Replace;
