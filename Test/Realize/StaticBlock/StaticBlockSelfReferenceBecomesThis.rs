use LibraryRest::Realize;
use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
use crate::Support::Fn::Fn as Helper_Fn;

/// A static block self-reference becomes `this`.
#[test]
pub fn Fn() {
	match Helper_Fn(
		"vs/workbench/services/thing/browser/thing.js",
		"class A {\n    static {\n        A.start();\n    }\n}\n",
	) {
		Realize::Outcome::Enum::Realized(Each) => {
			assert!(Each.contains("this.start();"));

			assert!(Each.contains(LibraryRest::StaticBlock::Marker::Const));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}
