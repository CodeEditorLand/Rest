//! # Test::Substitute::Materialize::Module::EmptyExportsIsRefused: a substitution with no exports is refused with its reason

/// A substitution with no exports is refused with its reason.
#[test]
pub fn Fn() {
	match Substitute::Materialize::Fn(
		&Substitute::Type::Substitution::TypeSubstitution {
			Exports: Vec::new(),

			Identity: "Test.EmptyExports".to_string(),

			IncludeDefault: false,

			OriginalModule: "vs/a.js".to_string(),

			ProviderModule: "vs/b.js".to_string(),

			Service: "testService",

			Surface: Substitute::Type::Surface::TypeSurfaceEnum::Export,
		},
	) {
		Substitute::Type::Materialization::TypeMaterialization::Refused {
			Reason,
		} => {
			assert_eq!(
				Reason,
				"a substitution with no exports would erase the module"
			);
		},

		Substitute::Type::Materialization::TypeMaterialization::Ok {
			..
		} => {
			panic!("a substitution with no exports must be refused");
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
