//! # Test::Substitute::Contract::Validation::DuplicateExportIsRefused: forwarding the same original export name twice is refused

/// Forwarding the same original export name twice is refused.
#[test]
pub fn Fn() {
	assert_eq!(
		Reason(&Substitute::Type::Substitution::TypeSubstitution {
			Exports: vec![
				Substitute::Type::ExportBinding::TypeExportBinding {
					Original: "A".to_string(),

					Replacement: "A".to_string(),
				},
				Substitute::Type::ExportBinding::TypeExportBinding {
					Original: "A".to_string(),

					Replacement: "B".to_string(),
				},
			],

			Identity: "Test.Duplicate".to_string(),

			IncludeDefault: false,

			OriginalModule: "vs/platform/service.js".to_string(),

			ProviderModule: "vs/platform/Other.js".to_string(),

			Service: "testService",

			Surface: Substitute::Type::Surface::TypeSurfaceEnum::Export,
		}),
		"a substitution must not forward one export name twice"
	);
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
