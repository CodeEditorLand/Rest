use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;

/// Two registry materialisations are equal: seven export contracts materialise
/// and three registration contracts refuse.
#[test]
pub fn Fn() {
	let First:Vec<Substitute::Type::Materialization::Enum> =
		Substitute::Contract::Registry::Registry::Fn()
			.iter()
			.map(Substitute::Materialize::Fn)
			.collect();

	let Second:Vec<Substitute::Type::Materialization::Enum> =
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
			Substitute::Type::Materialization::Enum::Ok { .. } => {
				Materialised += 1;
			},

			// The desktop search and both update modules are registration
			// surfaces, so a re-export is refused on purpose; every other
			// contract materialises.
			Substitute::Type::Materialization::Enum::Refused { Reason } => {
				assert!(Reason.contains("registration effect"), "{}", Reason);

				Registration += 1;
			},
		}
	}

	assert_eq!(Materialised, 7, "seven export-surface contracts materialise");

	assert_eq!(Registration, 3, "three registration-surface contracts refuse");
}
