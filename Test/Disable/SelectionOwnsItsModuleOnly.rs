/// A caller-supplied selection disables its own module and leaves another
/// module `NotOwned`.
#[test]
pub fn Fn() {

	let Selections = vec![Disable::Selection::Struct {
		Subject:Disable::Subject::Enum::Contribution(
			"workbench.contrib.example".to_string(),
		),

		Module:"workbench/contrib/example/browser/example.contribution.js"
			.to_string(),
	}];

	assert_eq!(
		Disable::Fn::Fn(
			&Selections,

			"vs/workbench/contrib/example/browser/example.contribution.js",

			"export function register() {}\n",
		),

		Disable::Outcome::Enum::Disabled(Disable::Body::Const.to_string())
	);

	assert_eq!(
		Disable::Fn::Fn(
			&Selections,

			"vs/workbench/contrib/update/browser/update.contribution.js",

			"export function register() {}\n",
		),

		Disable::Outcome::Enum::NotOwned,

		"a module the caller did not select is left alone"
	);
}

use LibraryRest::Disable;

use crate::Support::Witness::Fn as Witness;
