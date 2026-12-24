use LibraryRest::Replace;

use crate::Support::Rule::Fn as Rule;
use crate::Support::Source::Const as Source;

/// One applied rule and one absent rule produce `Changed` with the absent
/// literal listed.
#[test]
pub fn Fn() {
	let Text = "const other = 'vs/../../extensions';\n";

	match Replace::Literal::Fn::Fn(
		Text,
		&[
			Rule("'vs/../../extensions'", "'vs/../extensions'"),
			Rule("'vs/../../node_modules'", "'vs/../node_modules'"),
		],
		None,
	) {
		Replace::Literal::Outcome::Enum::Changed { Text, Absent } => {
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
