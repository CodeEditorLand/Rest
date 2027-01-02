//! # Test::Patch::Refusal::DriftedBytesAreRefused: a span whose bytes differ from `Expected` is refused as `Drift`

/// A span whose bytes differ from `Expected` is refused as `Drift`.
#[test]
pub fn Fn() {
	assert_eq!(
		Patch::Fn::Fn("const A = 1;", &[Replace(10, 11, "2", "3")]),
		Err(Patch::Refusal::PatchRefusal::Drift)
	);
}

use Syntactic::Text::Patch;

use crate::Support::Replace::Fn as Replace;
