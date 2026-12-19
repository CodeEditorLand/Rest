//! # Test::Substitute: one contract, one deterministic module
//!
//! ## What this is
//!
//! The specifier arithmetic and the materialised text of the two substitution
//! contracts, asserted byte for byte.
//!
//! ## Why it exists
//!
//! The re-export text is what the running editor loads instead of the
//! upstream module, so an off-by-one in the relative path is a module that
//! resolves to nothing at run time and compiles perfectly. The expected
//! strings below are the ones the replaced TypeScript
//! `Substitute/Materialize.ts` produced for the same contracts, so this test is
//! a differential check against the implementation being replaced, not a
//! restatement of the Rust code.
//!
//! ## What it refuses
//!
//! - A path assertion by shape: every specifier is compared as a whole string,
//!   so `./x.js` cannot pass as `../x.js`.
//! - A refusal by `is_err`: each refusal is matched to its reason, because two
//!   different mistakes must not look alike.
//! - A determinism claim without a second call: `SameInputSameBytes`
//!   materialises the registry twice and compares.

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

use Rest::Substitute;

/// The Electron IPC contract as declared.
fn Electron() -> Substitute::Type::Substitution {
	Substitute::Contract::ElectronIPCMainProcessService()
}

/// The shared-process contract as declared.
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
		"export { TauriMainProcessService as ElectronIPCMainProcessService } ",
		"from \"./TauriMainProcessService.js\";\n",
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
		"export { SharedProcessService } from \
		 \"../../../../platform/ipc/electron-browser/CELSharedProcessService.\
		 js\";\n",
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
		Exports:vec![Substitute::Type::ExportBinding {
			Original:"A".to_string(),

			Replacement:"A".to_string(),
		}],

		Identity:"Test.Empty".to_string(),

		IncludeDefault:false,

		OriginalModule:String::new(),

		ProviderModule:"vs/a.js".to_string(),

		Service:"testService",

		Surface:Substitute::Type::Surface::Export,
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
		Exports:Vec::new(),

		Identity:"Test.EmptyExports".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/a.js".to_string(),

		ProviderModule:"vs/b.js".to_string(),

		Service:"testService",

		Surface:Substitute::Type::Surface::Export,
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

	assert_eq!(First.len(), 10);

	let mut Materialised = 0usize;

	let mut Registration = 0usize;

	for Each in &First {
		match Each {
			Substitute::Type::Materialization::Ok { .. } => {
				Materialised += 1;
			},

			// The desktop search module's contract is its registration, so a
			// re-export is refused on purpose; every other contract
			// materialises.
			Substitute::Type::Materialization::Refused { Reason } => {
				assert!(Reason.contains("registration effect"), "{}", Reason);

				Registration += 1;
			},
		}
	}

	assert_eq!(Materialised, 9, "nine export-surface contracts materialise");

	assert_eq!(Registration, 1, "one registration-surface contract refuses");
}

#[test]
fn EveryMovedContractKeepsItsPlacement() {
	let Expected:Vec<(&str, &str)> = vec![
		("Rest.TelemetryService", "./CELNullTelemetryService.js"),
		("Rest.UpdateService", "./CELNullUpdateService.js"),
		("Rest.ExtensionGalleryService", "./CELNullExtensionGalleryService.js"),
		("Rest.BrowserSearchService", "../common/CELSearchService.js"),
		(
			"Rest.ExtensionScannerService",
			"../common/CELExtensionsScannerService.js",
		),
		(
			"Rest.BrowserExtensionScannerService",
			"../common/CELExtensionsScannerService.js",
		),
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

/// A contract with one binding between two module identities.
fn Contract(Original:&str, Provider:&str) -> Substitute::Type::Substitution {
	Substitute::Type::Substitution {
		Exports:vec![Substitute::Type::ExportBinding {
			Original:"A".to_string(),

			Replacement:"A".to_string(),
		}],

		Identity:"Test".to_string(),

		IncludeDefault:false,

		OriginalModule:Original.to_string(),

		ProviderModule:Provider.to_string(),

		Service:"testService",

		Surface:Substitute::Type::Surface::Export,
	}
}

/// The reason a contract was refused.
fn Reason(Each:&Substitute::Type::Substitution) -> String {
	match Substitute::Materialize::Fn(Each) {
		Substitute::Type::Materialization::Refused { Reason } => Reason,

		Substitute::Type::Materialization::Ok { .. } => {
			panic!("the contract must be refused");
		},
	}
}

#[test]
fn AbsoluteModuleIsRefused() {
	assert_eq!(
		Reason(&Contract("/vs/platform/service.js", "vs/platform/Other.js")),
		"a module identity must be relative to its root"
	);
}

#[test]
fn VolumeModuleIsRefused() {
	assert_eq!(
		Reason(&Contract(
			"C:\\vs\\platform\\service.js",
			"vs/platform/Other.js"
		)),
		"a module identity must not name a filesystem volume"
	);
}

#[test]
fn ParentTraversalIsRefused() {
	assert_eq!(
		Reason(&Contract("vs/../../outside.js", "vs/platform/Other.js")),
		"a module identity must not traverse above its root"
	);
}

#[test]
fn SelfSubstitutionIsRefused() {
	assert_eq!(
		Reason(&Contract("vs/platform/service.js", "vs/platform/service.js")),
		"a substitution must replace one module with another"
	);
}

#[test]
fn DuplicateExportIsRefused() {
	let Mutated = Substitute::Type::Substitution {
		Exports:vec![
			Substitute::Type::ExportBinding {
				Original:"A".to_string(),

				Replacement:"A".to_string(),
			},
			Substitute::Type::ExportBinding {
				Original:"A".to_string(),

				Replacement:"B".to_string(),
			},
		],

		Identity:"Test.Duplicate".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/platform/service.js".to_string(),

		ProviderModule:"vs/platform/Other.js".to_string(),

		Service:"testService",

		Surface:Substitute::Type::Surface::Export,
	};

	assert_eq!(
		Reason(&Mutated),
		"a substitution must not forward one export name twice"
	);
}

/// The contracts are checked against the pinned source tree, not assumed.
///
/// Two update contracts name `vs/platform/update/common/*.js`. The pinned
/// Editor has no such modules: the update service lives under
/// `vs/workbench/services/update/`. The test asserts the mismatch instead of
/// letting a stale target read as a resolved contract, and it fails if someone
/// silently retargets by basename without re-deriving the registration.
#[test]
fn ContractsAreCheckedAgainstThePinnedSource() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor");

	let Verdict = Rest::Substitute::Contract::Witness(&Root);

	assert_eq!(Verdict.len(), Rest::Substitute::Contract::Registry().len());

	let Update:Vec<&(String, bool)> = Verdict
		.iter()
		.filter(|(Identity, _)| Identity.contains("UpdateService"))
		.collect();

	assert!(!Update.is_empty(), "the update contracts are still declared");

	for (Identity, Present) in Update {
		assert!(
			!Present,
			"{} resolved against the pinned tree; the audit says it must not",
			Identity
		);
	}

	assert!(
		Verdict.iter().any(|(_, Present)| *Present),
		"the witness found no contract at all, which means the root is wrong"
	);
}

/// The desktop search module registers a service and exports nothing.
///
/// A re-export module would preserve nothing that mattered, so the contract is
/// refused rather than realised. This is the audit's finding D made executable.
#[test]
fn RegistrationSurfaceIsNotRealisedAsAReExport() {
	let Each = Substitute::Contract::SearchService();

	assert_eq!(Each.Surface, Substitute::Type::Surface::Registration);

	match Substitute::Materialize::Fn(&Each) {
		Substitute::Type::Materialization::Refused { Reason } => {
			assert!(Reason.contains("registration effect"), "{}", Reason);
		},

		Other => {
			panic!("expected a refusal, got {:?}", Other);
		},
	}
}

/// The browser module is consumed through exports, so it still materialises.
#[test]
fn ExportSurfaceStillMaterialises() {
	let Each = Substitute::Contract::BrowserSearchService();

	assert_eq!(Each.Surface, Substitute::Type::Surface::Export);

	assert!(matches!(
		Substitute::Materialize::Fn(&Each),
		Substitute::Type::Materialization::Ok { .. }
	));
}

/// Selection is by service token, so a moved module keeps its contract.
#[test]
fn ContractsAreSelectableByServiceToken() {
	let Search = Rest::Substitute::Contract::ForService("searchService");

	assert_eq!(Search.len(), 2, "desktop and browser both realise the token");

	assert!(Search.iter().any(|Each| {
		Each.Surface == Substitute::Type::Surface::Registration
	}));

	assert!(
		Search
			.iter()
			.any(|Each| Each.Surface == Substitute::Type::Surface::Export)
	);

	assert!(Rest::Substitute::Contract::ForService("nothing").is_empty());
}

/// Every contract names the service it is about.
#[test]
fn EveryContractNamesAService() {
	for Each in Substitute::Contract::Registry() {
		assert!(!Each.Service.is_empty(), "{}", Each.Identity);
	}
}
