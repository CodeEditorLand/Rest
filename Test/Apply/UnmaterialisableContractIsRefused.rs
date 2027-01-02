//! # Test::Apply::UnmaterialisableContractIsRefused: a contract missing its provider is refused with its reason and leaves the module alone

/// A contract missing its provider is refused with its reason and leaves the
/// module alone.
#[test]
pub fn Fn() {
	let Root = Root("Unmaterialisable");

	let Path = Write(&Root, "export class A {}\n");

	let Mutated = vec![Substitute::Type::Substitution::TypeSubstitution {
		Identity: "Test.NoProvider".to_string(),

		OriginalModule: Module.to_string(),

		ProviderModule: String::new(),

		Exports: vec![Substitute::Type::ExportBinding::TypeExportBinding {
			Original: "A".to_string(),

			Replacement: "A".to_string(),
		}],

		Service: "testService",

		Surface: Substitute::Type::Surface::TypeSurfaceEnum::Export,

		IncludeDefault: false,
	}];

	let Report = Apply::Fn::Fn(&Root, &Mutated);

	assert!(Report.Written.is_empty());

	assert_eq!(Report.Refused.len(), 1);

	assert_eq!(
		Report.Refused[0].Reason,
		"a substitution needs both an original module and a provider"
	);

	assert_eq!(
		std::fs::read_to_string(&Path).expect("the module is readable"),
		"export class A {}\n"
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Module::Const as Module,
	Root::Fn as Root,
	Selected::Fn as Selected,
	Write::Fn as Write,
};
