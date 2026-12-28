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

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
