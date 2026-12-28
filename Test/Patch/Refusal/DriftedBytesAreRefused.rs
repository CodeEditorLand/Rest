/// A span whose bytes differ from `Expected` is refused as `Drift`.
#[test]
pub fn Fn() {

	assert_eq!(
		Patch::Fn::Fn("const A = 1;", &[Replace(10, 11, "2", "3")]),

		Err(Patch::Refusal::Enum::Drift)
	);
}

use Syntactic::Text::Patch as Patch;

use crate::Support::Replace::Fn as Replace;
