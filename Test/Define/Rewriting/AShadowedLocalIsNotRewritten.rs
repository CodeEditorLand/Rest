use LibraryRest::Define;

use crate::Support::Rule::Fn as Rule;
use crate::Support::GlobalRule::Fn as GlobalRule;

/// A local binding that shadows a rule name is not rewritten.
#[test]
pub fn Fn() {
	let Out = Define::Fn::Fn(
		"import { isMacintosh } from \"./platform.js\";\nfunction F() { const \
		 isMacintosh = false; if (isMacintosh) { Local(); } }\n",
		"vs/base/common/window.js",
		&[Rule()],
	)
	.expect("the module parses")
	.expect("a rule owns the module");

	assert!(Out.contains("const isMacintosh = false;"), "{Out}");

	assert!(Out.contains("if (isMacintosh) { Local(); }"), "{Out}");
}
