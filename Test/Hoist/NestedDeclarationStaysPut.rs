//! # Test::Hoist::NestedDeclarationStaysPut: a nested declaration stays inside its enclosing function

/// A nested declaration stays inside its enclosing function.
#[test]
pub fn Fn() {
	match Hoist::Fn::Fn("function outer() {\n    function inner() {}\n}\n")
		.expect("the module parses")
	{
		Hoist::Outcome::HoistOutcomeEnum::Hoisted(Each) => {
			assert!(Each.contains("    function inner() {}"));
		},

		Other => {
			panic!("expected a hoist, got {:?}", Other);
		},
	}
}

use LibraryRest::Hoist;
