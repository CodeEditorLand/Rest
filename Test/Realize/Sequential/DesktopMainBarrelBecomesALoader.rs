//! # Test::Realize::Sequential::DesktopMainBarrelBecomesALoader: the desktop main barrel becomes a sequential loader

/// The desktop main barrel becomes a sequential loader.
#[test]
pub fn Fn() {
	match Helper_Fn(
		"vs/workbench/workbench.desktop.main.js",
		"import './a.js';\nimport './b.js';\n",
	) {
		Realize::Outcome::RealizeOutcomeEnum::Realized(Each) => {
			assert!(Each.contains("await import(_Imports[_i])"));

			assert!(Each.contains(LibraryRest::Sequential::Marker::Const));
		},

		Other => {
			panic!("expected a loader, got {:?}", Other);
		},
	}
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
