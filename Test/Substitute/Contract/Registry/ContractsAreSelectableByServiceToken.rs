//! # Test::Substitute::Contract::Registry::ContractsAreSelectableByServiceToken: `ForService("searchService")` returns both surfaces and an unknown token returns none

/// `ForService("searchService")` returns both surfaces and an unknown token
/// returns none.
#[test]
pub fn Fn() {
	let Search = LibraryRest::Substitute::Contract::Registry::ForService::Fn(
		"searchService",
	);

	assert_eq!(Search.len(), 2, "desktop and browser both realise the token");

	assert!(Search.iter().any(|Each| {
		Each.Surface == Substitute::Type::Surface::TypeSurfaceEnum::Registration
	}));

	assert!(Search.iter().any(|Each| {
		Each.Surface == Substitute::Type::Surface::TypeSurfaceEnum::Export
	}));

	assert!(
		LibraryRest::Substitute::Contract::Registry::ForService::Fn("nothing")
			.is_empty()
	);
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
