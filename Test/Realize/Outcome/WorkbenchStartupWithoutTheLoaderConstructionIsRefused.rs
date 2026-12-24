use LibraryRest::Realize;
use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
use crate::Support::Fn::Fn as Helper_Fn;

/// A workbench module without the loader construction is refused with a reason
/// naming the base URL.
#[test]
pub fn Fn() {
	match Helper_Fn(
		"vs/code/electron-browser/workbench/workbench.js",
		"const a = 1;\n",
	) {
		Realize::Outcome::Enum::Refused(Reason) => {
			assert!(Reason.contains("base URL"), "{}", Reason);
		},

		Other => {
			panic!("expected a refusal, got {:?}", Other);
		},
	}
}
