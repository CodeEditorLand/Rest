//! # Test::Realize::Strip::CSSImportBecomesALoaderCall: a side-effect CSS import becomes the loader call

/// A side-effect CSS import becomes the loader call.
#[test]
pub fn Fn() {
	assert_eq!(
		Helper_Fn("vs/editor/common/module.js", "import './a.css';\n"),
		Realize::Outcome::RealizeOutcomeEnum::Realized(
			"window._LOAD_CSS_WORKER?.(new \
			 URL(\"./a.css\", import.meta.url).pathname);\n"
				.to_string()
		)
	);
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
