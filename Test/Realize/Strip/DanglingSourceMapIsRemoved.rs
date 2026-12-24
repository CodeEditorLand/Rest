/// A dangling source-map comment is removed.
#[test]
pub fn Fn() {
	assert_eq!(
		Helper_Fn(
			"vs/editor/common/module.js",
			"code();\n//# sourceMappingURL=module.js.map\n"
		),
		Realize::Outcome::Enum::Realized("code();\n".to_string())
	);
}

use LibraryRest::Realize;
use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
use crate::Support::Fn::Fn as Helper_Fn;
