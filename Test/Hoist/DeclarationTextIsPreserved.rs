//! # Test::Hoist::DeclarationTextIsPreserved: the moved declaration's bytes are preserved exactly

/// The moved declaration's bytes are preserved exactly.
#[test]
pub fn Fn() {
	match Hoist::Fn::Fn(
		"function f(a, b) {\n    return a + b;\n}\nconst x = f(1, 2);\n",
	)
	.expect("the module parses")
	{
		Hoist::Outcome::HoistOutcomeEnum::Hoisted(Each) => {
			assert!(Each.contains("function f(a, b) {\n    return a + b;\n}"));
		},

		Other => {
			panic!("expected a hoist, got {:?}", Other);
		},
	}
}

use LibraryRest::Hoist;
