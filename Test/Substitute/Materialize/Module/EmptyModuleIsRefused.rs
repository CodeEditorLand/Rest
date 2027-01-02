//! # Test::Substitute::Materialize::Module::EmptyModuleIsRefused: an empty original module is refused with its reason

/// An empty original module is refused with its reason.
#[test]
pub fn Fn() {
	match Substitute::Materialize::Fn(
		&Substitute::Type::Substitution::TypeSubstitution {
			Exports: vec![Substitute::Type::ExportBinding::TypeExportBinding {
				Original: "A".to_string(),

				Replacement: "A".to_string(),
			}],

			Identity: "Test.Empty".to_string(),

			IncludeDefault: false,

			OriginalModule: String::new(),

			ProviderModule: "vs/a.js".to_string(),

			Service: "testService",

			Surface: Substitute::Type::Surface::TypeSurfaceEnum::Export,
		},
	) {
		Substitute::Type::Materialization::TypeMaterialization::Refused {
			Reason,
		} => {
			assert_eq!(
				Reason,
				"a substitution needs both an original module and a provider"
			);
		},

		Substitute::Type::Materialization::TypeMaterialization::Ok {
			..
		} => {
			panic!("an empty module must be refused");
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
