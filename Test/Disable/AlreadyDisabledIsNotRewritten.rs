/// A module already holding the inert body reports `AlreadyDisabled`.
#[test]
pub fn Fn() {

	assert_eq!(
		Disable::Fn::Fn(
			&Witness(),

			"vs/workbench/contrib/processExplorer/electron-browser/processExplorer.contribution.js",

			Disable::Body::Const,
		),

		Disable::Outcome::Enum::AlreadyDisabled
	);
}

use LibraryRest::Disable;

use crate::Support::Witness::Fn as Witness;
