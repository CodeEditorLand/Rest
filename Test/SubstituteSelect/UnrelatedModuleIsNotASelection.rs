//! # Test::SubstituteSelect::UnrelatedModuleIsNotASelection: an unrelated module selects nothing

/// An unrelated module selects nothing.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Select::Fn(&Contracts(), "vs/editor/common/model.js"),
		Substitute::Select::Selection::SelectSelectionEnum::None
	);
}

use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
