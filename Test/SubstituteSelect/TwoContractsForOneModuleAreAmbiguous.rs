//! # Test::SubstituteSelect::TwoContractsForOneModuleAreAmbiguous: two contracts naming one module report both identities as ambiguous

/// Two contracts naming one module report both identities as ambiguous.
#[test]
pub fn Fn() {
	match Substitute::Select::Fn(
		&vec![
			Substitute::Contract::Service::ElectronIPCMainProcessService::Fn(),
			Substitute::Type::Substitution::TypeSubstitution {
				Identity: "Test.Second".to_string(),

				OriginalModule: "vs/platform/ipc/electron-browser/\
				                mainProcessService.js"
					.to_string(),

				ProviderModule: "vs/platform/ipc/electron-browser/Other.js"
					.to_string(),

				Exports: vec![
					Substitute::Type::ExportBinding::TypeExportBinding {
						Original: "A".to_string(),

						Replacement: "A".to_string(),
					},
				],

				Service: "testService",

				Surface: Substitute::Type::Surface::TypeSurfaceEnum::Export,

				IncludeDefault: false,
			},
		],
		"vs/platform/ipc/electron-browser/mainProcessService.js",
	) {
		Substitute::Select::Selection::SelectSelectionEnum::Ambiguous {
			Identities,
		} => {
			assert_eq!(
				Identities,
				vec![
					"Rest.ElectronIPCMainProcessService".to_string(),
					"Test.Second".to_string(),
				]
			);
		},

		Other => {
			panic!("expected an ambiguity, got {:?}", Other);
		},
	}
}

use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
