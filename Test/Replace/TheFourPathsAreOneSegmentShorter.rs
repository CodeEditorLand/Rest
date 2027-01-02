//! # Test::Replace::TheFourPathsAreOneSegmentShorter: every rule applies, the marker is prepended and no `vs/../../` path remains

/// Every rule applies, the marker is prepended and no `vs/../../` path remains.
#[test]
pub fn Fn() {
	let Text = match Replace::Literal::Fn::Fn(
		Source,
		&Replace::Package::NodeModules::Fn(),
		Some(Replace::Package::NodeModulesMarker::Const),
	) {
		Replace::Literal::Outcome::LiteralOutcomeEnum::Changed {
			Text,

			Absent,
		} => {
			assert!(Absent.is_empty(), "every rule applied");

			Text
		},

		Other => {
			panic!("expected a change, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Replace::Package::NodeModulesMarker::Const));

	assert!(Text.contains("'vs/../extensions'"));

	assert!(Text.contains("'vs/../node_modules'"));

	assert!(Text.contains("'vs/../node_modules.asar'"));

	assert!(Text.contains("'vs/../node_modules.asar.unpacked'"));

	assert!(!Text.contains("'vs/../../"));
}

use LibraryRest::Replace;

use crate::Support::{Rule::Fn as Rule, Source::Const as Source};
