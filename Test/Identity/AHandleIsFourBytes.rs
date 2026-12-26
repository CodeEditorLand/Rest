/// Every handle type is four bytes wide.
#[test]
pub fn Fn() {

	assert_eq!(std::mem::size_of::<Identity::ModuleID::Struct>(), 4);

	assert_eq!(std::mem::size_of::<Identity::OperationID::Struct>(), 4);

	assert_eq!(std::mem::size_of::<Identity::ResourceID::Struct>(), 4);

	assert_eq!(std::mem::size_of::<Identity::SymbolID::Struct>(), 4);
}

use LibraryRest::Identity;
