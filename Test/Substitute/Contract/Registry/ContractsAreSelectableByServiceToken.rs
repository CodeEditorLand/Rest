use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;

/// `ForService("searchService")` returns both surfaces and an unknown token
/// returns none.
#[test]
pub fn Fn() {
	let Search = LibraryRest::Substitute::Contract::Registry::ForService::Fn("searchService");

	assert_eq!(Search.len(), 2, "desktop and browser both realise the token");

	assert!(Search.iter().any(|Each| {
		Each.Surface == Substitute::Type::Surface::Enum::Registration
	}));

	assert!(
		Search
			.iter()
			.any(|Each| Each.Surface == Substitute::Type::Surface::Enum::Export)
	);

	assert!(
		LibraryRest::Substitute::Contract::Registry::ForService::Fn("nothing").is_empty()
	);
}
