//! # Test::Hoist::TwoDeclarationsKeepTheirOrder: two hoisted declarations keep their relative order

/// Two hoisted declarations keep their relative order.
#[test]
pub fn Fn() {
	match Hoist::Fn::Fn("function a() {}\nfunction b() {}\nconst c = 1;\n")
		.expect("the module parses")
	{
		Hoist::Outcome::HoistOutcomeEnum::Hoisted(Each) => {
			assert!(
				Each.find("function a").expect("a")
					< Each.find("function b").expect("b")
			);
		},

		Other => {
			panic!("expected a hoist, got {:?}", Other);
		},
	}
}

use LibraryRest::Hoist;
