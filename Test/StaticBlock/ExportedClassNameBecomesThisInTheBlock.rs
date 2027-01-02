//! # Test::StaticBlock::ExportedClassNameBecomesThisInTheBlock: an exported class is still a top-level class declaration for the rewrite

/// An exported class is still a top-level class declaration for the rewrite.
#[test]
pub fn Fn() {
	let Text = match StaticBlock::Fn::Fn(
		"export class A {\n    static {\n        A.start();\n    }\n}\n",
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
