//! # Test::Replace::PartiallyAbsentRuleIsReported: one applied rule and one absent rule produce `Changed` with the absent literal listed

/// One applied rule and one absent rule produce `Changed` with the absent
/// literal listed.
#[test]
pub fn Fn() {
	match Replace::Literal::Fn::Fn(
		"const other = 'vs/../../extensions';\n",
		&[
			Rule("'vs/../../extensions'", "'vs/../extensions'"),
			Rule("'vs/../../node_modules'", "'vs/../node_modules'"),
		],
		None,
	) {
		Replace::Literal::Outcome::LiteralOutcomeEnum::Changed {
			Text,

			Absent,
		} => {
			assert!(Text.contains("'vs/../extensions'"));

			assert_eq!(Absent, vec!["'vs/../../node_modules'".to_string()]);
		},

		Other => {
			panic!(
				"one rule applies, so the pass changes the text: {:?}",
				Other
			);
		},
	}
}

use LibraryRest::Replace;

use crate::Support::{Rule::Fn as Rule, Source::Const as Source};
