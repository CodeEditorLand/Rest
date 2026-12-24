use LibraryRest::Realize;
use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
use crate::Support::Fn::Fn as Helper_Fn;

/// A disabled contribution becomes the inert `Disable::Body`.
#[test]
pub fn Fn() {
	assert_eq!(
		Helper_Fn(
			"vs/workbench/contrib/update/browser/update.contribution.js",
			"export function register() {}\n",
		),
		Realize::Outcome::Enum::Realized(LibraryRest::Disable::Body::Const.to_string())
	);
}
