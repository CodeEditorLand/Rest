//! # Test::SubstituteSelect::LeadingDotSlashIsIgnored: a leading `./` is ignored before matching

/// A leading `./` is ignored before matching.
#[test]
pub fn Fn() {
	match Substitute::Select::Fn(
		&Contracts(),
		"./vs/workbench/services/sharedProcess/electron-browser/\
		 sharedProcessService.js",
	) {
		Substitute::Select::Selection::SelectSelectionEnum::One(Each) => {
			assert_eq!(Each.Identity, "Rest.SharedProcessService");
		},

		Other => {
			panic!("expected one contract, got {:?}", Other);
		},
	}
}

use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
