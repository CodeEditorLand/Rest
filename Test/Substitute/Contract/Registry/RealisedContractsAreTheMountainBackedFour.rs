//! # Test::Substitute::Contract::Registry::RealisedContractsAreTheMountainBackedFour: `Realised` is the registry of services Rest ships a real provider for: identities are unique and non-empty and every contract names a provider module

/// `Realised` is the registry of services Rest ships a real provider for:
/// identities are unique and non-empty, every contract carries a provider
/// module and materialises to `Ok`, and both Export and Registration surfaces
/// are represented.
#[test]
pub fn Fn() {
	let Realised = Substitute::Contract::Registry::Realised::Fn();

	assert!(!Realised.is_empty());

	let mut Identities: bbtree::unsync::BBTreeSet<&str> =
		bbtree::unsync::BBTreeSet::new();

	let mut Exports = 0usize;

	let mut Registrations = 0usize;

	for Each in &Realised {
		assert!(!Each.Identity.is_empty());

		assert!(
			Identities.insert(Each.Identity),
			"duplicate realised contract {}",
			Each.Identity
		);

		assert!(!Each.ProviderModule.is_empty(), "{}", Each.Identity);

		match Each.Surface {
			Substitute::Type::Surface::TypeSurfaceEnum::Export => Exports += 1,

			Substitute::Type::Surface::TypeSurfaceEnum::Registration => {
				Registrations += 1
			},
		}

		assert!(
			matches!(
				Substitute::Materialize::Fn(Each),
				Substitute::Type::Materialization::TypeMaterialization::Ok { .. }
			),
			"{} must materialise",
			Each.Identity
		);
	}

	assert!(Exports > 0 && Registrations > 0);
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
