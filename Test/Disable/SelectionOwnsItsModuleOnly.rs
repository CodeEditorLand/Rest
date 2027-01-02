//! # Test::Disable::SelectionOwnsItsModuleOnly: a caller-supplied selection disables its own module and leaves another module `NotOwned`

/// A caller-supplied selection disables its own module and leaves another
/// module `NotOwned`.
#[test]
pub fn Fn() {
	let Selections = vec![Disable::Selection::DisableSelectionRow {
		Subject: Disable::Subject::DisableSubjectEnum::Contribution(
			"workbench.contrib.example".to_string(),
		),

		Module: "workbench/contrib/example/browser/example.contribution.js"
			.to_string(),
	}];

	assert_eq!(
		Disable::Fn::Fn(
			&Selections,
			"vs/workbench/contrib/example/browser/example.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::DisableOutcomeEnum::Disabled(
			Disable::Body::Const.to_string()
		)
	);

	assert_eq!(
		Disable::Fn::Fn(
			&Selections,
			"vs/workbench/contrib/update/browser/update.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::DisableOutcomeEnum::NotOwned,
		"a module the caller did not select is left alone"
	);
}

use LibraryRest::Disable;

use crate::Support::Witness::Fn as Witness;
