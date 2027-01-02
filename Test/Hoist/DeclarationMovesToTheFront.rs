//! # Test::Hoist::DeclarationMovesToTheFront: a top-level declaration moves before the call with the marker prepended

/// A top-level declaration moves before the call with the marker prepended.
#[test]
pub fn Fn() {
	let Text =
		match Hoist::Fn::Fn("console.log(1);\nfunction f() { return 1; }\n")
			.expect("the module parses")
		{
			Hoist::Outcome::HoistOutcomeEnum::Hoisted(Each) => Each,

			Other => {
				panic!("expected a hoist, got {:?}", Other);
			},
		};

	assert!(Text.starts_with(Hoist::Marker::Const));

	assert!(Text.contains("function f() { return 1; }"));

	assert!(
		Text.find("function f()").expect("the declaration is present")
			< Text.find("console.log(1);").expect("the call is present")
	);
}

use LibraryRest::Hoist;
