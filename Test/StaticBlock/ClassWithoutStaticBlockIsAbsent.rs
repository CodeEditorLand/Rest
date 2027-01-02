//! # Test::StaticBlock::ClassWithoutStaticBlockIsAbsent: a class with no static block is `Absent`

/// A class with no static block is `Absent`.
#[test]
pub fn Fn() {
	assert_eq!(
		StaticBlock::Fn::Fn("class A { method() { return A; } }\n")
			.expect("the module parses"),
		StaticBlock::Outcome::StaticBlockOutcomeEnum::Absent
	);
}

use LibraryRest::StaticBlock;
