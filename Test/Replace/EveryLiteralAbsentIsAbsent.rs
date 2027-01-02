//! # Test::Replace::EveryLiteralAbsentIsAbsent: with every literal absent the outcome is `Absent` with all four finds

/// With every literal absent the outcome is `Absent` with all four finds.
#[test]
pub fn Fn() {
	let Outcome = Replace::Literal::Fn::Fn(
		"const unrelated = 1;\n",
		&Replace::Package::NodeModules::Fn(),
		Some(Replace::Package::NodeModulesMarker::Const),
	);

	assert_eq!(
		Outcome,
		Replace::Literal::Outcome::LiteralOutcomeEnum::Absent(
			Replace::Package::NodeModules::Fn()
				.into_iter()
				.map(|Each| Each.Find)
				.collect()
		)
	);
}

use LibraryRest::Replace;

use crate::Support::{Rule::Fn as Rule, Source::Const as Source};
