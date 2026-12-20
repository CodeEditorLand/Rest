//! # Test::Apply: selection precedes reading, refusal is a record
//!
//! ## Contract
//!
//! - Suite over `Apply::Fn(<Root>, <Selected>) -> Report`: an owned module is
//!   replaced by its re-export, a second run writes nothing, an unrelated
//!   module is untouched, a binary artifact is not read as a module, and an
//!   ambiguous or unmaterialisable contract is refused with its reason.
//! - `MUST NOT` share a fixture directory: each test owns and clears
//!   `CARGO_TARGET_TMPDIR/Apply/<Name>` (mechanism: `Root`).
//! - `MUST NOT` assert on the report alone: every outcome reads the bytes on
//!   disk back (mechanism: `std::fs::read_to_string`).
//!
//! ## Limits
//!
//! - Tests only the `ElectronIPCMainProcessService` contract and the two
//!   refusal paths it constructs; other contracts are not exercised here.
//! - Does not test the full compiler pipeline; `Compile` owns the end-to-end
//!   probes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

use Rest::{Apply, Substitute};

/// A directory this test owns, empty on entry.
fn Root(Name:&str) -> PathBuf {
	let Path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("Apply").join(Name);

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(&Path).expect("the fixture root is creatable");

	Path
}

/// The Electron IPC module path inside a root.
const Module:&str = "vs/platform/ipc/electron-browser/mainProcessService.js";

/// The one contract these fixtures select.
fn Selected() -> Vec<Substitute::Type::Substitution> {
	vec![Substitute::Contract::ElectronIPCMainProcessService()]
}

/// Write the module under a root and return its path.
fn Write(Root:&Path, Text:&str) -> PathBuf {
	let Path = Root.join(Module);

	std::fs::create_dir_all(Path.parent().expect("the module has a directory"))
		.expect("the directory is creatable");

	std::fs::write(&Path, Text).expect("the module is written");

	Path
}

/// An owned module is replaced with the re-export of the selected contract.
#[test]
fn OwnedModuleIsRewritten() {
	let Root = Root("Rewrite");

	let Path = Write(&Root, "export class ElectronIPCMainProcessService {}\n");

	let Report = Apply::Fn(&Root, &Selected());

	assert_eq!(Report.Written, vec![Path.clone()]);

	assert_eq!(Report.Unchanged, 0);

	assert!(Report.Refused.is_empty());

	assert_eq!(
		std::fs::read_to_string(&Path).expect("the module is readable"),
		concat!(
			"export { TauriMainProcessService as \
			 ElectronIPCMainProcessService } ",
			"from \"./TauriMainProcessService.js\";\n",
		)
	);
}

/// A non-JavaScript artifact under the root is not read as a module.
#[test]
fn BinaryArtifactIsNotReadAsAModule() {
	let Root = Root("Binary");

	let Path = Root.join("vs/editor/common/icon.png");

	std::fs::create_dir_all(
		Path.parent().expect("the artifact has a directory"),
	)
	.expect("the directory is creatable");

	std::fs::write(&Path, [0x89u8, 0x50, 0x4E, 0x47, 0x00, 0xFF])
		.expect("the artifact is written");

	let Report = Apply::Fn(&Root, &[]);

	assert!(Report.Written.is_empty());

	assert!(Report.Refused.is_empty(), "{:?}", Report.Refused);
}

/// A second application over the same tree writes nothing and reports one
/// unchanged module.
#[test]
fn SecondRunWritesNothing() {
	let Root = Root("Second");

	Write(&Root, "export class ElectronIPCMainProcessService {}\n");

	Apply::Fn(&Root, &Selected());

	let Report = Apply::Fn(&Root, &Selected());

	assert!(Report.Written.is_empty());

	assert_eq!(Report.Unchanged, 1);

	assert!(Report.Refused.is_empty());
}

/// A module no contract owns keeps its bytes and is not counted.
#[test]
fn UnrelatedModuleIsLeftAlone() {
	let Root = Root("Unrelated");

	let Path = Root.join("vs/editor/common/model.js");

	std::fs::create_dir_all(Path.parent().expect("the module has a directory"))
		.expect("the directory is creatable");

	std::fs::write(&Path, "export const Model = 1;\n")
		.expect("the module is written");

	let Report = Apply::Fn(&Root, &[]);

	assert!(Report.Written.is_empty());

	assert_eq!(Report.Unchanged, 0);

	assert!(Report.Refused.is_empty());

	assert_eq!(
		std::fs::read_to_string(&Path).expect("the module is readable"),
		"export const Model = 1;\n"
	);
}

/// Two contracts owning one module are refused and the module is left alone.
#[test]
fn AmbiguousContractIsRefused() {
	let Root = Root("Ambiguous");

	let Path = Write(&Root, "export class ElectronIPCMainProcessService {}\n");

	let Before =
		std::fs::read_to_string(&Path).expect("the module is readable");

	let Mutated = vec![
		Substitute::Contract::ElectronIPCMainProcessService(),
		Substitute::Type::Substitution {
			Identity:"Test.Second".to_string(),

			OriginalModule:Module.to_string(),

			ProviderModule:"vs/platform/ipc/electron-browser/Other.js"
				.to_string(),

			Exports:vec![Substitute::Type::ExportBinding {
				Original:"A".to_string(),

				Replacement:"A".to_string(),
			}],

			Service:"testService",

			Surface:Substitute::Type::Surface::Export,

			IncludeDefault:false,
		},
	];

	let Report = Apply::Fn(&Root, &Mutated);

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

/// A contract missing its provider is refused with its reason and leaves the
/// module alone.
#[test]
fn UnmaterialisableContractIsRefused() {

	let Root = Root("Unmaterialisable");

	let Path = Write(&Root, "export class A {}\n");

	let Mutated = vec![Substitute::Type::Substitution {
		Identity:"Test.NoProvider".to_string(),

		OriginalModule:Module.to_string(),

		ProviderModule:String::new(),

		Exports:vec![Substitute::Type::ExportBinding {
			Original:"A".to_string(),

			Replacement:"A".to_string(),
		}],

		Service:"testService",

		Surface:Substitute::Type::Surface::Export,

		IncludeDefault:false,
	}];

	let Report = Apply::Fn(&Root, &Mutated);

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
