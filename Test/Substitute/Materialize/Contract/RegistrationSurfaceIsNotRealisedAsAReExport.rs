/// The desktop search module's contract is a registration surface.
///
/// `Materialize::Fn` refuses a re-export for `Surface::Registration` even
/// though the contract declares bindings, and reports the registration effect
/// as its reason.
#[test]
pub fn Fn() {
	let Each = Substitute::Contract::Search::SearchService::Fn();

	assert_eq!(Each.Surface, Substitute::Type::Surface::Enum::Registration);

	match Substitute::Materialize::Fn(&Each) {
		Substitute::Type::Materialization::Enum::Refused { Reason } => {
			assert!(Reason.contains("registration effect"), "{}", Reason);
		},

		Other => {
			panic!("expected a refusal, got {:?}", Other);
		},
	}
}

use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;
