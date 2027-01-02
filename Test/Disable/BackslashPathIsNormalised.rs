//! # Test::Disable::BackslashPathIsNormalised: a backslash-separated module path is normalised and owned

/// A backslash-separated module path is normalised and owned.
#[test]
pub fn Fn() {
	assert_eq!(
		Disable::Fn::Fn(
			&Witness(),
			"vs\\workbench\\contrib\\issue\\browser\\issue.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::DisableOutcomeEnum::Disabled(
			Disable::Body::Const.to_string()
		)
	);
}

use LibraryRest::Disable;

use crate::Support::Witness::Fn as Witness;
