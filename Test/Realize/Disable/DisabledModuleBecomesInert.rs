//! # Test::Realize::Disable::DisabledModuleBecomesInert: a disabled contribution becomes the inert `Disable::Body`

/// A disabled contribution becomes the inert `Disable::Body`.
#[test]
pub fn Fn() {
	assert_eq!(
		Helper_Fn(
			"vs/workbench/contrib/update/browser/update.contribution.js",
			"export function register() {}\n",
		),
		Realize::Outcome::RealizeOutcomeEnum::Realized(
			LibraryRest::Disable::Body::Const.to_string()
		)
	);
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
