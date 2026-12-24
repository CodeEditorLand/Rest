use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;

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
