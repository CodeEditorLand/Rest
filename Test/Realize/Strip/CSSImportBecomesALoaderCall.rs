use LibraryRest::Realize;
use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
use crate::Support::Fn::Fn as Helper_Fn;

/// A side-effect CSS import becomes the loader call.
#[test]
pub fn Fn() {
	assert_eq!(
		Helper_Fn("vs/editor/common/module.js", "import './a.css';\n"),
		Realize::Outcome::Enum::Realized(
			"window._LOAD_CSS_WORKER?.(new \
			 URL(\"./a.css\", import.meta.url).pathname);\n"
				.to_string()
		)
	);
}
