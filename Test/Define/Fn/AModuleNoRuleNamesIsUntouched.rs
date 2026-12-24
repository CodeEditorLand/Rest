use LibraryRest::Define;

use crate::Support::Rule::Fn as Rule;
use crate::Support::GlobalRule::Fn as GlobalRule;

/// A module no rule names returns `Ok(None)`.
#[test]
pub fn Fn() {
	assert_eq!(
		Define::Fn::Fn(
			"export const X = 1;\n",
			"vs/base/common/other.js",
			&[Rule()]
		)
		.expect("parses"),
		None
	);
}
