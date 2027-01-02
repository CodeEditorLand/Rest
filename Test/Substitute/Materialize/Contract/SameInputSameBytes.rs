//! # Test::Substitute::Materialize::Contract::SameInputSameBytes: two registry materialisations are equal: seven export contracts materialise and three registration contracts refuse

/// Two registry materialisations are equal: seven export contracts materialise
/// and three registration contracts refuse.
#[test]
pub fn Fn() {
	let First: Vec<Substitute::Type::Materialization::TypeMaterialization> =
		Substitute::Contract::Registry::Registry::Fn()
			.iter()
			.map(Substitute::Materialize::Fn)
			.collect();

	let Second: Vec<Substitute::Type::Materialization::TypeMaterialization> =
		Substitute::Contract::Registry::Registry::Fn()
			.iter()
			.map(Substitute::Materialize::Fn)
			.collect();

	assert_eq!(First, Second);

	assert_eq!(First.len(), 10);

	let mut Materialised = 0usize;

	let mut Registration = 0usize;

	for Each in &First {
		match Each {
			Substitute::Type::Materialization::TypeMaterialization::Ok { .. } => {
				Materialised += 1;
			},

			// The desktop search and both update modules are registration
			// surfaces, so a re-export is refused on purpose; every other
			// contract materialises.
			Substitute::Type::Materialization::TypeMaterialization::Refused { Reason } => {
				assert!(Reason.contains("registration effect"), "{}", Reason);

				Registration += 1;
			},
		}
	}

	assert_eq!(Materialised, 7, "seven export-surface contracts materialise");

	assert_eq!(Registration, 3, "three registration-surface contracts refuse");
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
