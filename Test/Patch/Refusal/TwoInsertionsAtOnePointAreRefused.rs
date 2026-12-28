/// Two insertions at the same point are refused as `AmbiguousInsertion`.
#[test]
pub fn Fn() {

	assert_eq!(
		Patch::Fn::Fn(
			"body",

			&[Replace(2, 2, "", "A"), Replace(2, 2, "", "B")]
		),

		Err(Patch::Refusal::Enum::AmbiguousInsertion)
	);
}

use Syntactic::Text::Patch as Patch;

use crate::Support::Replace::Fn as Replace;
