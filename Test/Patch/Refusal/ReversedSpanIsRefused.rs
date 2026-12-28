/// A span whose end precedes its start is refused as `Range`.
#[test]
pub fn Fn() {

	assert_eq!(
		Patch::Fn::Fn("abc", &[Replace(2, 1, "", "")]),

		Err(Patch::Refusal::Enum::Range)
	);
}

use Syntactic::Text::Patch as Patch;

use crate::Support::Replace::Fn as Replace;
