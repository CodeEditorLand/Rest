/// The browser search contract has `Surface::Export` and materialises.
#[test]
pub fn Fn() {

	let Each = Substitute::Contract::Search::BrowserSearchService::Fn();

	assert_eq!(Each.Surface, Substitute::Type::Surface::Enum::Export);

	assert!(matches!(
		Substitute::Materialize::Fn(&Each),

		Substitute::Type::Materialization::Enum::Ok { .. }
	));
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
