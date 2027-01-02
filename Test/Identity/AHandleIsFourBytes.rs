//! # Test::Identity::AHandleIsFourBytes: every handle type is four bytes wide

/// Every handle type is four bytes wide.
#[test]
pub fn Fn() {
	assert_eq!(std::mem::size_of::<Identity::ModuleID::IdentityModuleID>(), 4);

	assert_eq!(
		std::mem::size_of::<Identity::OperationID::IdentityOperationID>(),
		4
	);

	assert_eq!(
		std::mem::size_of::<Identity::ResourceID::IdentityResourceID>(),
		4
	);

	assert_eq!(std::mem::size_of::<Identity::SymbolID::IdentitySymbolID>(), 4);
}

use LibraryRest::Identity;
