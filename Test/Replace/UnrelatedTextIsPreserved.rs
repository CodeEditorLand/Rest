/// A rule that does not match its literal leaves the other paths intact.
#[test]
pub fn Fn() {
	match Replace::Literal::Fn::Fn(
		Source,
		&[Rule("'vs/../../extensions'", "'vs/../extensions'")],
		None,
	) {
		Replace::Literal::Outcome::Enum::Changed { Text, .. } => {
			assert!(
				Text.contains(
					"const nodeModulesPath = 'vs/../../node_modules';"
				)
			);
		},

		Other => {
			panic!("expected a change, got {:?}", Other);
		},
	}
}

use LibraryRest::Replace;

use crate::Support::Rule::Fn as Rule;
use crate::Support::Source::Const as Source;
