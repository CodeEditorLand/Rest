//! # Test::Substitute::Support::Contract: a contract with one binding between two module identities

/// A contract with one binding between two module identities.
pub fn Fn(
	Original: &str,

	Provider: &str,
) -> Substitute::Type::Substitution::TypeSubstitution {
	Substitute::Type::Substitution::TypeSubstitution {
		Exports: vec![Substitute::Type::ExportBinding::TypeExportBinding {
			Original: "A".to_string(),

			Replacement: "A".to_string(),
		}],

		Identity: "Test".to_string(),

		IncludeDefault: false,

		OriginalModule: Original.to_string(),

		ProviderModule: Provider.to_string(),

		Service: "testService",

		Surface: Substitute::Type::Surface::TypeSurfaceEnum::Export,
	}
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
