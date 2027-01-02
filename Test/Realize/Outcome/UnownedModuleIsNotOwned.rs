//! # Test::Realize::Outcome::UnownedModuleIsNotOwned: a module no family owns is `NotOwned`

/// A module no family owns is `NotOwned`.
#[test]
pub fn Fn() {
	assert_eq!(
		Helper_Fn("vs/editor/common/model.js", "export const Model = 1;\n"),
		Realize::Outcome::RealizeOutcomeEnum::NotOwned
	);
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
