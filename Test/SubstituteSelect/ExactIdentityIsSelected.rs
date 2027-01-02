//! # Test::SubstituteSelect::ExactIdentityIsSelected: an exact module identity selects its contract

/// An exact module identity selects its contract.
#[test]
pub fn Fn() {
	match Substitute::Select::Fn(
		&Contracts(),
		"vs/platform/ipc/electron-browser/mainProcessService.js",
	) {
		Substitute::Select::Selection::SelectSelectionEnum::One(Each) => {
			assert_eq!(Each.Identity, "Rest.ElectronIPCMainProcessService");
		},

		Other => {
			panic!("expected one contract, got {:?}", Other);
		},
	}
}

use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
