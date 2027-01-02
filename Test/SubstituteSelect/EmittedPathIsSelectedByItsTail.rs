//! # Test::SubstituteSelect::EmittedPathIsSelectedByItsTail: an emitted path ending in the contract's module selects it

/// An emitted path ending in the contract's module selects it.
#[test]
pub fn Fn() {
	match Substitute::Select::Fn(
		&Contracts(),
		"Target/Static/Application/vs/platform/ipc/electron-browser/\
		 mainProcessService.js",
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
