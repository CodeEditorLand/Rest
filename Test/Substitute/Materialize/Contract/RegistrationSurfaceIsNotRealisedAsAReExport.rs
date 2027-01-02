//! # Test::Substitute::Materialize::Contract::RegistrationSurfaceIsNotRealisedAsAReExport: the desktop search module's contract is a registration surface

/// The desktop search module's contract is a registration surface.
///
/// `Materialize::Fn` refuses a re-export for `Surface::Registration` even
/// though the contract declares bindings, and reports the registration effect
/// as its reason.
#[test]
pub fn Fn() {
	let Each = Substitute::Contract::Search::SearchService::Fn();

	assert_eq!(
		Each.Surface,
		Substitute::Type::Surface::TypeSurfaceEnum::Registration
	);

	match Substitute::Materialize::Fn(&Each) {
		Substitute::Type::Materialization::TypeMaterialization::Refused {
			Reason,
		} => {
			assert!(Reason.contains("registration effect"), "{}", Reason);
		},

		Other => {
			panic!("expected a refusal, got {:?}", Other);
		},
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
