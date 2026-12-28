/// A span past the end of the source is refused as `Range`.
#[test]
pub fn Fn() {

	assert_eq!(
		Patch::Fn::Fn("abc", &[Replace(0, 4, "abc", "")]),

		Err(Patch::Refusal::Enum::Range)
	);
}

use Syntactic::Text::Patch as Patch;

use crate::Support::Replace::Fn as Replace;
