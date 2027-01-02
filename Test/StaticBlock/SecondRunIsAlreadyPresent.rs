//! # Test::StaticBlock::SecondRunIsAlreadyPresent: a second run over the marked text is `AlreadyPresent`

/// A second run over the marked text is `AlreadyPresent`.
#[test]
pub fn Fn() {
	assert_eq!(
		StaticBlock::Fn::Fn(
			&(match StaticBlock::Fn::Fn(
				"class A {\n    static {\n        A.start();\n    }\n}\n",
			)
			.expect("the module parses")
			{
				StaticBlock::Outcome::StaticBlockOutcomeEnum::Rewritten(
					Each,
				) => Each,

				Other => {
					panic!("expected a rewrite, got {:?}", Other);
				},
			})
		)
		.expect("the module parses"),
		StaticBlock::Outcome::StaticBlockOutcomeEnum::AlreadyPresent
	);
}

use LibraryRest::StaticBlock;
