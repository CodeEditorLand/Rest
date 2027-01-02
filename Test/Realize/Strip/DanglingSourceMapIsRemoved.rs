//! # Test::Realize::Strip::DanglingSourceMapIsRemoved: a dangling source-map comment is removed

/// A dangling source-map comment is removed.
#[test]
pub fn Fn() {
	assert_eq!(
		Helper_Fn(
			"vs/editor/common/module.js",
			"code();\n//# sourceMappingURL=module.js.map\n"
		),
		Realize::Outcome::RealizeOutcomeEnum::Realized("code();\n".to_string())
	);
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
