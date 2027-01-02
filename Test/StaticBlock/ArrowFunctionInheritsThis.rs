//! # Test::StaticBlock::ArrowFunctionInheritsThis: an arrow function inside the block gets `this`, because it inherits it

/// An arrow function inside the block gets `this`, because it inherits it.
#[test]
pub fn Fn() {
	match StaticBlock::Fn::Fn(concat!(
		"class A {\n",
		"    static {\n",
		"        const read = () => A.value;\n",
		"    }\n",
		"}\n",
	))
	.expect("the module parses")
	{
		StaticBlock::Outcome::StaticBlockOutcomeEnum::Rewritten(Each) => {
			assert!(Each.contains("() => this.value"));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

use LibraryRest::StaticBlock;
