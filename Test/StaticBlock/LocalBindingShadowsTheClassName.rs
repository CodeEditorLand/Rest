//! # Test::StaticBlock::LocalBindingShadowsTheClassName: a binding the block declares shadows the class name

/// A binding the block declares shadows the class name.
#[test]
pub fn Fn() {
	match StaticBlock::Fn::Fn(concat!(
		"class Example {\n",
		"    static {\n",
		"        const Example = 7;\n",
		"        consume(Example);\n",
		"    }\n",
		"}\n",
	))
	.expect("the module parses")
	{
		StaticBlock::Outcome::StaticBlockOutcomeEnum::Absent => {},

		StaticBlock::Outcome::StaticBlockOutcomeEnum::Rewritten(Each) => {
			panic!("the shadowed reference must not become `this`: {}", Each);
		},

		Other => {
			panic!("unexpected {:?}", Other);
		},
	}
}

use LibraryRest::StaticBlock;
