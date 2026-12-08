//! # Test::Substitute: one contract, one deterministic module
//!
//! ## What this is
//!
//! The specifier arithmetic and the materialised text of the two substitution
//! contracts Output declared, asserted byte for byte.
//!
//! ## Why it exists
//!
//! The re-export text is what the running editor loads instead of the
//! upstream module, so an off-by-one in the relative path is a module that
//! resolves to nothing at run time and compiles perfectly. The expected
//! strings below are the ones Output's `Substitute/Materialize.ts` produced
//! for the same contracts, so this test is a differential check against the
//! implementation being replaced, not a restatement of the Rust code.
//!
//! ## What it refuses
//!
//! - A path assertion by shape: every specifier is compared as a whole string,
//!   so `./x.js` cannot pass as `../x.js`.
//! - A refusal by `is_err`: each refusal is matched to its reason, because two
//!   different mistakes must not look alike.
//! - A determinism claim without a second call: `SameInputSameBytes`
//!   materialises the registry twice and compares.

use Library::Substitute;

/// The Electron IPC contract, as Output declared it.
fn Electron() -> Substitute::Type::Substitution {
	Substitute::Contract::ElectronIPCMainProcessService()
}

/// The shared-process contract, as Output declared it.
fn Shared() -> Substitute::Type::Substitution {
	Substitute::Contract::SharedProcessService()
}

#[test]
fn SiblingProviderIsOneStepAway() {
	let Specifier = Substitute::Materialize::Specifier(
		"vs/platform/ipc/electron-browser/mainProcessService.js",
		"vs/platform/ipc/electron-browser/TauriMainProcessService.js",
	);

	assert_eq!(Specifier, Some("./TauriMainProcessService.js".to_string()));
}

#[test]
fn CrossTreeProviderClimbsOut() {
	let Specifier = Substitute::Materialize::Specifier(
		"vs/platform/ipc/electron-browser/mainProcessService.js",
		"vs/workbench/services/ipc/TauriMainProcessService.js",
	);

	assert_eq!(
		Specifier,
		Some(
			"../../../workbench/services/ipc/TauriMainProcessService.js"
				.to_string()
		)
	);
}

#[test]
fn BackslashIdentityIsNormalised() {
	let Specifier = Substitute::Materialize::Specifier(
		"vs\\platform\\ipc\\mainProcessService.js",
		"vs/platform/ipc/Tauri.js",
	);

	assert_eq!(Specifier, Some("./Tauri.js".to_string()));
}

#[test]
fn NoDirectoryIsRefused() {
	let Specifier = Substitute::Materialize::Specifier(
		"mainProcessService.js",
		"vs/platform/ipc/TauriMainProcessService.js",
	);

	assert_eq!(Specifier, None);
}

#[test]
fn ProviderOutsideRootIsRefused() {
	let Specifier = Substitute::Materialize::Specifier("vs/a.js", "other/b.js");

	assert_eq!(Specifier, None);
}

#[test]
fn RenameIsForwardedAsAlias() {
	let Each = Substitute::Materialize::Fn(&Electron());

	let Expected = concat!(
		"export {\n",
		"\tTauriMainProcessService as ElectronIPCMainProcessService,\n",
		"} from \"./TauriMainProcessService.js\";\n",
	);

	assert_eq!(
		Each,
		Substitute::Type::Materialization::Ok {
			Specifier:"./TauriMainProcessService.js".to_string(),

			Source:Expected.to_string(),
		}
	);
}

#[test]
fn SameNameIsForwardedBare() {
	let Each = Substitute::Materialize::Fn(&Shared());

	let Expected = concat!(
		"export {\n",
		"\tSharedProcessService,\n",
		"} from \"../../../../platform/ipc/electron-browser/\
		 CELSharedProcessService.js\";\n",
		"export { default } from \
		 \"../../../../platform/ipc/electron-browser/CELSharedProcessService.\
		 js\";\n",
	);

	assert_eq!(
		Each,
		Substitute::Type::Materialization::Ok {
			Specifier:"../../../../platform/ipc/electron-browser/\
			           CELSharedProcessService.js"
				.to_string(),

			Source:Expected.to_string(),
		}
	);
}

#[test]
fn EmptyModuleIsRefused() {
	let Mutated = Substitute::Type::Substitution {
		Identity:"Test.Empty".to_string(),

		OriginalModule:String::new(),

		ProviderModule:"vs/a.js".to_string(),

		Exports:vec![Substitute::Type::ExportBinding {
			Original:"A".to_string(),

			Replacement:"A".to_string(),
		}],

		IncludeDefault:false,
	};

	match Substitute::Materialize::Fn(&Mutated) {
		Substitute::Type::Materialization::Refused { Reason } => {
			assert_eq!(
				Reason,
				"a substitution needs both an original module and a provider"
			);
		},

		Substitute::Type::Materialization::Ok { .. } => {
			panic!("an empty module must be refused");
		},
	}
}

#[test]
fn EmptyExportsIsRefused() {
	let Mutated = Substitute::Type::Substitution {
		Identity:"Test.EmptyExports".to_string(),

		OriginalModule:"vs/a.js".to_string(),

		ProviderModule:"vs/b.js".to_string(),

		Exports:Vec::new(),

		IncludeDefault:false,
	};

	match Substitute::Materialize::Fn(&Mutated) {
		Substitute::Type::Materialization::Refused { Reason } => {
			assert_eq!(
				Reason,
				"a substitution with no exports would erase the module"
			);
		},

		Substitute::Type::Materialization::Ok { .. } => {
			panic!("a substitution with no exports must be refused");
		},
	}
}

#[test]
fn SameInputSameBytes() {
	let First:Vec<Substitute::Type::Materialization> =
		Substitute::Contract::Registry()
			.iter()
			.map(Substitute::Materialize::Fn)
			.collect();

	let Second:Vec<Substitute::Type::Materialization> =
		Substitute::Contract::Registry()
			.iter()
			.map(Substitute::Materialize::Fn)
			.collect();

	assert_eq!(First, Second);

	assert_eq!(First.len(), 8);

	for Each in &First {
		match Each {
			Substitute::Type::Materialization::Ok { .. } => {},

			Substitute::Type::Materialization::Refused { Reason } => {
				panic!("a moved contract must materialise: {}", Reason);
			},
		}
	}
}

#[test]
fn EveryMovedContractKeepsItsPlacement() {
	let Expected:Vec<(&str, &str)> = vec![
		("Output.TelemetryService", "./CELNullTelemetryService.js"),
		("Output.UpdateService", "./CELNullUpdateService.js"),
		(
			"Output.ExtensionGalleryService",
			"./CELNullExtensionGalleryService.js",
		),
		("Output.SearchService", "../common/CELSearchService.js"),
		("Output.BrowserSearchService", "../common/CELSearchService.js"),
	];

	for (Identity, Specifier) in Expected {
		let Each = Substitute::Contract::Registry()
			.into_iter()
			.find(|Each| Each.Identity == Identity)
			.expect("the contract is in the registry");

		match Substitute::Materialize::Fn(&Each) {
			Substitute::Type::Materialization::Ok {
				Specifier: Actual, ..
			} => {
				assert_eq!(Actual, Specifier, "{}", Identity);
			},

			Substitute::Type::Materialization::Refused { Reason } => {
				panic!("{} must materialise: {}", Identity, Reason);
			},
		}
	}
}
