/// A module no family owns is `NotOwned`.
#[test]
pub fn Fn() {
	assert_eq!(
		Helper_Fn("vs/editor/common/model.js", "export const Model = 1;\n"),
		Realize::Outcome::Enum::NotOwned
	);
}

use LibraryRest::Realize;
use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
use crate::Support::Fn::Fn as Helper_Fn;
