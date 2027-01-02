//! # Test::Realize::Compose::AnAlreadySatisfiedOperationDoesNotStopALaterOne: an already-satisfied package-path operation does not stop the CSS rewrite

/// An already-satisfied package-path operation does not stop the CSS rewrite.
#[test]
pub fn Fn() {
	match Helper_Fn(
		"vs/editor/common/theme.js",
		concat!(
			"/* __LAND_NODE_MODULES_PATH_PATCHED__ */\n",
			"import './theme.css';\n",
		),
	) {
		Realize::Outcome::RealizeOutcomeEnum::Realized(Each) => {
			assert!(
				Each.contains("_LOAD_CSS_WORKER"),
				"the CSS import was realised"
			);
		},

		Other => {
			panic!("expected a realization, got {:?}", Other);
		},
	}
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
