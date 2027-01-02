//! # Test::Apply::AmbiguousContractIsRefused: two contracts owning one module are refused and the module is left alone

/// Two contracts owning one module are refused and the module is left alone.
#[test]
pub fn Fn() {
	let Root = Root("Ambiguous");

	let Path = Write(&Root, "export class ElectronIPCMainProcessService {}\n");

	let Before =
		std::fs::read_to_string(&Path).expect("the module is readable");

	let Mutated = vec![
		Substitute::Contract::Service::ElectronIPCMainProcessService::Fn(),
		Substitute::Type::Substitution::TypeSubstitution {
			Identity: "Test.Second".to_string(),

			OriginalModule: Module.to_string(),

			ProviderModule: "vs/platform/ipc/electron-browser/Other.js"
				.to_string(),

			Exports: vec![Substitute::Type::ExportBinding::TypeExportBinding {
				Original: "A".to_string(),

				Replacement: "A".to_string(),
			}],

			Service: "testService",

			Surface: Substitute::Type::Surface::TypeSurfaceEnum::Export,

			IncludeDefault: false,
		},
	];

	let Report = Apply::Fn::Fn(&Root, &Mutated);

	assert!(Report.Written.is_empty());

	assert!(
		Report
			.Refused
			.iter()
			.any(|Each| Each.Reason.contains("more than one contract")),
		"{:?}",
		Report.Refused
	);

	assert_eq!(
		std::fs::read_to_string(&Path).expect("the module is readable"),
		Before,
		"an ambiguous contract must leave the module alone"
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
