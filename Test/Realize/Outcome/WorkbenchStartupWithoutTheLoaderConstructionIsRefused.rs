//! # Test::Realize::Outcome::WorkbenchStartupWithoutTheLoaderConstructionIsRefused: a workbench module without the loader construction is refused with a reason naming the base URL

/// A workbench module without the loader construction is refused with a reason
/// naming the base URL.
#[test]
pub fn Fn() {
	match Helper_Fn(
		"vs/code/electron-browser/workbench/workbench.js",
		"const a = 1;\n",
	) {
		Realize::Outcome::RealizeOutcomeEnum::Refused(Reason) => {
			assert!(Reason.contains("base URL"), "{}", Reason);
		},

		Other => {
			panic!("expected a refusal, got {:?}", Other);
		},
	}
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
