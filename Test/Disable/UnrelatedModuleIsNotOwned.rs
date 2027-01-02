//! # Test::Disable::UnrelatedModuleIsNotOwned: a module no selection names is `NotOwned`

/// A module no selection names is `NotOwned`.
#[test]
pub fn Fn() {
	assert_eq!(
		Disable::Fn::Fn(
			&Witness(),
			"vs/workbench/contrib/search/browser/search.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::DisableOutcomeEnum::NotOwned
	);
}

use LibraryRest::Disable;

use crate::Support::Witness::Fn as Witness;
