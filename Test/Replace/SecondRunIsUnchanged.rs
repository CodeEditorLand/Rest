//! # Test::Replace::SecondRunIsUnchanged: a second run over the marker-carrying text is `Unchanged`

/// A second run over the marker-carrying text is `Unchanged`.
#[test]
pub fn Fn() {
	assert_eq!(
		Replace::Literal::Fn::Fn(
			&(match Replace::Literal::Fn::Fn(
				Source,
				&Replace::Package::NodeModules::Fn(),
				Some(Replace::Package::NodeModulesMarker::Const),
			) {
				Replace::Literal::Outcome::LiteralOutcomeEnum::Changed {
					Text,
					..
				} => Text,

				Other => {
					panic!("expected a change, got {:?}", Other);
				},
			}),
			&Replace::Package::NodeModules::Fn(),
			Some(Replace::Package::NodeModulesMarker::Const),
		),
		Replace::Literal::Outcome::LiteralOutcomeEnum::Unchanged
	);
}

use LibraryRest::Replace;

use crate::Support::{Rule::Fn as Rule, Source::Const as Source};
