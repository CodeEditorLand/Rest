use LibraryRest::Define;

use crate::Support::Rule::Fn as Rule;
use crate::Support::GlobalRule::Fn as GlobalRule;

/// Applying the same rule to already folded text returns `Ok(None)`.
#[test]
pub fn Fn() {
	assert_eq!(
		Define::Fn::Fn(
			&Define::Fn::Fn(
				"import { isMacintosh } from \"./platform.js\";\nif \
				 (isMacintosh) { Mac(); }\n",
				"vs/base/common/window.js",
				&[Rule()]
			)
			.expect("parses")
			.expect("rewritten"),
			"vs/base/common/window.js",
			&[Rule()]
		)
		.expect("parses"),
		None,
		"a second run finds nothing to fold"
	);
}
