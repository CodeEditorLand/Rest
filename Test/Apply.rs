//! # Test::Apply: selection precedes reading, refusal is a record
//!
//! ## What this is
//!
//! The runner over a real directory: an owned module is replaced, a second run
//! writes nothing, an unowned module is untouched, and both refusals are
//! reported rather than swallowed.
//!
//! ## Why it exists
//!
//! The failure this replaces is a build that reports success while a required
//! re-export was never applied. `SecondRunWritesNothing` is the other half:
//! a runner that rewrites every owned module on every build is correct and
//! unusable.
//!
//! ## What it refuses
//!
//! - A shared directory: each test owns one under `CARGO_TARGET_TMPDIR` and
//!   clears it first.
//! - An assertion on the report alone: the bytes on disk are read back.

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
			"export {\n",
			"\tTauriMainProcessService as ElectronIPCMainProcessService,\n",
			"} from \"./TauriMainProcessService.js\";\n",
		)
	);
}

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
