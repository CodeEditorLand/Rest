//! # Test::Substitute::Contract::Registry::EveryContractNamesAService: every registry contract has a non-empty `Service` token

/// Every registry contract has a non-empty `Service` token.
#[test]
pub fn Fn() {
	for Each in Substitute::Contract::Registry::Registry::Fn() {
		assert!(!Each.Service.is_empty(), "{}", Each.Identity);
	}
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
