//! # Test::Hoist::SecondHoistIsAlreadyPresent: hoisting already hoisted text reports `AlreadyPresent`

/// Hoisting already hoisted text reports `AlreadyPresent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Hoist::Fn::Fn(
			&(match Hoist::Fn::Fn("function f() {}\nconst a = 1;\n")
				.expect("the module parses")
			{
				Hoist::Outcome::HoistOutcomeEnum::Hoisted(Each) => Each,

				Other => {
					panic!("expected a hoist, got {:?}", Other);
				},
			})
		)
		.expect("the module parses"),
		Hoist::Outcome::HoistOutcomeEnum::AlreadyPresent
	);
}

use LibraryRest::Hoist;
