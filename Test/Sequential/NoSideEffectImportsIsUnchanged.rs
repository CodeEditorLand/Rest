//! # Test::Sequential::NoSideEffectImportsIsUnchanged: a module with no side-effect imports is `Unchanged`

/// A module with no side-effect imports is `Unchanged`.
#[test]
pub fn Fn() {
	assert_eq!(
		Sequential::Fn::Fn("const a = 1;\n", false).expect("the module parses"),
		Sequential::Outcome::SequentialOutcomeEnum::Unchanged
	);
}

use LibraryRest::Sequential;

use crate::Support::Barrel::Const as Barrel;
