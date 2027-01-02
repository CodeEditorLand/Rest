//! # Test::StaticBlock::ClassNameBecomesThisInTheBlock: the class name inside its static block becomes `this` under the marker

/// The class name inside its static block becomes `this` under the marker.
#[test]
pub fn Fn() {
	let Text = match StaticBlock::Fn::Fn(
		"class A {\n    static {\n        A.start();\n    }\n}\n",
	)
	.expect("the module parses")
	{
		StaticBlock::Outcome::StaticBlockOutcomeEnum::Rewritten(Each) => Each,

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(StaticBlock::Marker::Const));

	assert!(Text.contains("        this.start();"));

	assert!(!Text.contains("        A.start();"));
}

use LibraryRest::StaticBlock;
