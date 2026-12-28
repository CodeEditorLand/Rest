/// Two overlapping spans are refused as `Overlap`.
#[test]
pub fn Fn() {

	assert_eq!(
		Patch::Fn::Fn(
			"abcdef",

			&[Replace(0, 3, "abc", "x"), Replace(2, 4, "cd", "y")],
		),

		Err(Patch::Refusal::Enum::Overlap)
	);
}

use Syntactic::Text::Patch as Patch;

use crate::Support::Replace::Fn as Replace;
