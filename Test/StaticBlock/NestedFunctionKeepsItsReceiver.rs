//! # Test::StaticBlock::NestedFunctionKeepsItsReceiver: a nested function keeps the class name while the block-level reference becomes `this`

/// A nested function keeps the class name while the block-level reference
/// becomes `this`.
#[test]
pub fn Fn() {
	match StaticBlock::Fn::Fn(concat!(
		"class A {\n",
		"    static {\n",
		"        function inner() { return A.x; }\n",
		"        A.y();\n",
		"    }\n",
		"}\n",
	))
	.expect("the module parses")
	{
		StaticBlock::Outcome::StaticBlockOutcomeEnum::Rewritten(Each) => {
			assert!(Each.contains("function inner() { return A.x; }"));

			assert!(Each.contains("        this.y();"));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

use LibraryRest::StaticBlock;
