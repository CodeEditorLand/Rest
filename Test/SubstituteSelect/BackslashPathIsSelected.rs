//! # Test::SubstituteSelect::BackslashPathIsSelected: a backslash path selects the contract after normalisation

/// A backslash path selects the contract after normalisation.
#[test]
pub fn Fn() {
	match Substitute::Select::Fn(
		&Contracts(),
		"vs\\platform\\ipc\\electron-browser\\mainProcessService.js",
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
