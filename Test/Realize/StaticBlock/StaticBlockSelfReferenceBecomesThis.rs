//! # Test::Realize::StaticBlock::StaticBlockSelfReferenceBecomesThis: a static block self-reference becomes `this`

/// A static block self-reference becomes `this`.
#[test]
pub fn Fn() {
	match Helper_Fn(
		"vs/workbench/services/thing/browser/thing.js",
		"class A {\n    static {\n        A.start();\n    }\n}\n",
	) {
		Realize::Outcome::RealizeOutcomeEnum::Realized(Each) => {
			assert!(Each.contains("this.start();"));

			assert!(Each.contains(LibraryRest::StaticBlock::Marker::Const));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
