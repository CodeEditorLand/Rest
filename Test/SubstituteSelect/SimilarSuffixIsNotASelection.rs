//! # Test::SubstituteSelect::SimilarSuffixIsNotASelection: a path ending in a longer name is not selected

/// A path ending in a longer name is not selected.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Select::Fn(
			&Contracts(),
			"vs/platform/ipc/electron-browser/otherMainProcessService.js",
		),
		Substitute::Select::Selection::SelectSelectionEnum::None
	);
}

use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
