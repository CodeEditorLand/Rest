//! # Test::Hoist::ModuleWithoutDeclarationIsAbsent: a module with no declaration reports `Absent`

/// A module with no declaration reports `Absent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Hoist::Fn::Fn("const a = 1;\n").expect("the module parses"),
		Hoist::Outcome::HoistOutcomeEnum::Absent
	);
}

use LibraryRest::Hoist;
