//! # Test::Substitute: one contract, one deterministic module
//!
//! ## Contract
//!
//! - `Specifier(<OriginalModule>, <ProviderModule>) -> Option<String>`:
//!   `Substitute::Materialize::Specifier` returns the relative specifier for a
//!   sibling provider (`./TauriMainProcessService.js`), climbs out for a
//!   cross-tree provider, normalises backslashes, and returns `None` for a
//!   module with no directory or a provider outside the root.
//! - `Materialize::Fn(<Substitution>) -> Materialization`: a renamed binding is
//!   forwarded as an alias, a same-name binding is forwarded bare, and
//!   `IncludeDefault` adds a `default` re-export.
//! - Refuses an empty original module, no exports, an absolute or volume module
//!   identity, a parent traversal, a self-substitution and a duplicate original
//!   export name, each matched to its exact reason (mechanism:
//!   `Materialization::Refused { Reason }`).
//! - `SameInputSameBytes`: materialising the ten-contract registry twice
//!   produces identical results; seven export-surface contracts materialise and
//!   the three registration-surface contracts refuse (mechanism: `assert_eq!`).
//! - `EveryMovedContractKeepsItsPlacement`: the five export-surface contracts
//!   that move keep their expected specifier.
//! - `ContractsAreCheckedAgainstThePinnedSource`: `Contract::Witness` over the
//!   pinned Editor finds every contract's original module, including both
//!   retargeted workbench update modules.
//! - `RealisedContractsAreTheMountainBackedFour`: `Contract::Realised` returns
//!   the telemetry, both update and gallery contracts.
//! - `InstallWritesProvidersAndReplacesOnce`: `Substitute::Install` places the
//!   three provider modules over the four realised contracts, copies the
//!   upstream gallery module beside its provider, writes the re-exports and is
//!   idempotent on a second run.
//! - `ContractsAreSelectableByServiceToken`: `Contract::ForService` returns
//!   both `searchService` contracts, one per `Surface`, and an unknown token
//!   returns an empty vector.
//! - `MUST` compare each specifier and re-export byte for byte and match each
//!   refusal to its reason (mechanism: exact string and `Reason` assertions).
//!
//! ## Limits
//!
//! - The expected re-export strings are fixed literals in this file, not
//!   recomputed from `Substitute`; they are not a live differential against
//!   another implementation.
//! - Tests the declared registry and the mutation cases constructed here; it
//!   does not exercise `Apply` writing a module or `Infer` reading one.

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

use LibraryRest::Substitute;

/// The Electron IPC contract as declared.
fn Electron() -> Substitute::Type::Substitution {
	Substitute::Contract::ElectronIPCMainProcessService()
}

/// The shared-process contract as declared.
fn Shared() -> Substitute::Type::Substitution {
	Substitute::Contract::SharedProcessService()
}

/// A sibling provider yields a `./` specifier.
#[test]
fn SiblingProviderIsOneStepAway() {
	assert_eq!(
		Substitute::Materialize::Specifier(
			"vs/platform/ipc/electron-browser/mainProcessService.js",
			"vs/platform/ipc/electron-browser/TauriMainProcessService.js",
		),
		Some("./TauriMainProcessService.js".to_string())
	);
}

/// A provider in another tree yields a parent-relative specifier.
#[test]
fn CrossTreeProviderClimbsOut() {
	assert_eq!(
		Substitute::Materialize::Specifier(
			"vs/platform/ipc/electron-browser/mainProcessService.js",
			"vs/workbench/services/ipc/TauriMainProcessService.js",
		),
		Some(
			"../../../workbench/services/ipc/TauriMainProcessService.js"
				.to_string()
		)
	);
}

/// Backslashes in the original module are normalised before computing the
/// specifier.
#[test]
fn BackslashIdentityIsNormalised() {
	assert_eq!(
		Substitute::Materialize::Specifier(
			"vs\\platform\\ipc\\mainProcessService.js",
			"vs/platform/ipc/Tauri.js",
		),
		Some("./Tauri.js".to_string())
	);
}

/// An original module with no directory yields `None`.
#[test]
fn NoDirectoryIsRefused() {
	assert_eq!(
		Substitute::Materialize::Specifier(
			"mainProcessService.js",
			"vs/platform/ipc/TauriMainProcessService.js",
		),
		None
	);
}

/// A provider outside the module root yields `None`.
#[test]
fn ProviderOutsideRootIsRefused() {
	assert_eq!(
		Substitute::Materialize::Specifier("vs/a.js", "other/b.js"),
		None
	);
}

/// A renamed export is re-exported as `Provider as Original`.
#[test]
fn RenameIsForwardedAsAlias() {
	assert_eq!(
		Substitute::Materialize::Fn(&Electron()),
		Substitute::Type::Materialization::Ok {
			Specifier:"./TauriMainProcessService.js".to_string(),

			Source:concat!(
				"export { TauriMainProcessService as \
				 ElectronIPCMainProcessService } ",
				"from \"./TauriMainProcessService.js\";\n",
			)
			.to_string(),
		}
	);
}

/// A same-name export is re-exported bare and the default is forwarded.
#[test]
fn SameNameIsForwardedBare() {
	assert_eq!(
		Substitute::Materialize::Fn(&Shared()),
		Substitute::Type::Materialization::Ok {
			Specifier:"../../../../platform/ipc/electron-browser/\
			           CELSharedProcessService.js"
				.to_string(),

			Source:concat!(
				"export { SharedProcessService } from \
				 \"../../../../platform/ipc/electron-browser/\
				 CELSharedProcessService.js\";\n",
				"export { default } from \
				 \"../../../../platform/ipc/electron-browser/\
				 CELSharedProcessService.js\";\n",
			)
			.to_string(),
		}
	);
}

/// An empty original module is refused with its reason.
#[test]
fn EmptyModuleIsRefused() {
	match Substitute::Materialize::Fn(&Substitute::Type::Substitution {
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
	}) {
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

/// A substitution with no exports is refused with its reason.
#[test]
fn EmptyExportsIsRefused() {
	match Substitute::Materialize::Fn(&Substitute::Type::Substitution {
		Exports:Vec::new(),

		Identity:"Test.EmptyExports".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/a.js".to_string(),

		ProviderModule:"vs/b.js".to_string(),

		Service:"testService",

		Surface:Substitute::Type::Surface::Export,
	}) {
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

/// Two registry materialisations are equal: seven export contracts materialise
/// and three registration contracts refuse.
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

			// The desktop search and both update modules are registration
			// surfaces, so a re-export is refused on purpose; every other
			// contract materialises.
			Substitute::Type::Materialization::Refused { Reason } => {
				assert!(Reason.contains("registration effect"), "{}", Reason);

				Registration += 1;
			},
		}
	}

	assert_eq!(Materialised, 7, "seven export-surface contracts materialise");

	assert_eq!(Registration, 3, "three registration-surface contracts refuse");
}

/// Each moved contract materialises with its expected relative specifier.
#[test]
fn EveryMovedContractKeepsItsPlacement() {
	let Expected:Vec<(&str, &str)> = vec![
		("Rest.TelemetryService", "./CELTelemetryService.js"),
		("Rest.ExtensionGalleryService", "./CELGalleryService.js"),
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
		match Substitute::Materialize::Fn(
			&Substitute::Contract::Registry()
				.into_iter()
				.find(|Each| Each.Identity == Identity)
				.expect("the contract is in the registry"),
		) {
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

/// The refusal reason of a contract.
///
/// # Panics
///
/// Panics when the contract materialises instead of being refused.
fn Reason(Each:&Substitute::Type::Substitution) -> String {
	match Substitute::Materialize::Fn(Each) {
		Substitute::Type::Materialization::Refused { Reason } => Reason,

		Substitute::Type::Materialization::Ok { .. } => {
			panic!("the contract must be refused");
		},
	}
}

/// An absolute module identity is refused.
#[test]
fn AbsoluteModuleIsRefused() {
	assert_eq!(
		Reason(&Contract("/vs/platform/service.js", "vs/platform/Other.js")),
		"a module identity must be relative to its root"
	);
}

/// A module identity naming a filesystem volume is refused.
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

/// A module identity traversing above the root is refused.
#[test]
fn ParentTraversalIsRefused() {
	assert_eq!(
		Reason(&Contract("vs/../../outside.js", "vs/platform/Other.js")),
		"a module identity must not traverse above its root"
	);
}

/// Replacing a module with itself is refused.
#[test]
fn SelfSubstitutionIsRefused() {
	assert_eq!(
		Reason(&Contract("vs/platform/service.js", "vs/platform/service.js")),
		"a substitution must replace one module with another"
	);
}

/// Forwarding the same original export name twice is refused.
#[test]
fn DuplicateExportIsRefused() {
	assert_eq!(
		Reason(&Substitute::Type::Substitution {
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
		}),
		"a substitution must not forward one export name twice"
	);
}

/// The contracts are checked against the pinned source tree, not assumed.
///
/// Both update contracts name the real workbench modules under
/// `vs/workbench/services/update/`; the older
/// `vs/platform/update/common/*.js` targets were absent from the pinned tree.
/// The test asserts that every contract's original module exists, so a stale
/// target cannot read as a resolved contract.
#[test]
fn ContractsAreCheckedAgainstThePinnedSource() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor");

	let Verdict = LibraryRest::Substitute::Contract::Witness(&Root);

	assert_eq!(
		Verdict.len(),
		LibraryRest::Substitute::Contract::Registry().len()
	);

	let Update:Vec<&(String, bool)> = Verdict
		.iter()
		.filter(|(Identity, _)| Identity.contains("UpdateService"))
		.collect();

	assert!(!Update.is_empty(), "the update contracts are still declared");

	for (Identity, Present) in Update {
		assert!(*Present, "{} must resolve against the pinned tree", Identity);
	}

	assert!(
		Verdict.iter().all(|(_, Present)| *Present),
		"every contract's original module must exist in the pinned tree"
	);
}

/// The desktop search module's contract is a registration surface.
///
/// `Materialize::Fn` refuses a re-export for `Surface::Registration` even
/// though the contract declares bindings, and reports the registration effect
/// as its reason.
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

/// The browser search contract has `Surface::Export` and materialises.
#[test]
fn ExportSurfaceStillMaterialises() {
	let Each = Substitute::Contract::BrowserSearchService();

	assert_eq!(Each.Surface, Substitute::Type::Surface::Export);

	assert!(matches!(
		Substitute::Materialize::Fn(&Each),
		Substitute::Type::Materialization::Ok { .. }
	));
}

/// `ForService("searchService")` returns both surfaces and an unknown token
/// returns none.
#[test]
fn ContractsAreSelectableByServiceToken() {
	let Search = LibraryRest::Substitute::Contract::ForService("searchService");

	assert_eq!(Search.len(), 2, "desktop and browser both realise the token");

	assert!(Search.iter().any(|Each| {
		Each.Surface == Substitute::Type::Surface::Registration
	}));

	assert!(
		Search
			.iter()
			.any(|Each| Each.Surface == Substitute::Type::Surface::Export)
	);

	assert!(
		LibraryRest::Substitute::Contract::ForService("nothing").is_empty()
	);
}

/// Every registry contract has a non-empty `Service` token.
#[test]
fn EveryContractNamesAService() {
	for Each in Substitute::Contract::Registry() {
		assert!(!Each.Service.is_empty(), "{}", Each.Identity);
	}
}

/// `Realised` is exactly the services Rest ships a real provider for.
#[test]
fn RealisedContractsAreTheMountainBackedFour() {
	let Realised = Substitute::Contract::Realised();

	assert_eq!(Realised.len(), 4);

	assert!(Realised.iter().any(|Each| {
		Each.Identity == "Rest.TelemetryService"
			&& Each.Surface == Substitute::Type::Surface::Export
	}));

	assert!(Realised.iter().any(|Each| {
		Each.Identity == "Rest.ExtensionGalleryService"
			&& Each.Surface == Substitute::Type::Surface::Export
	}));

	for Identity in ["Rest.UpdateService", "Rest.AbstractUpdateService"] {
		let Each = Realised
			.iter()
			.find(|Each| Each.Identity == Identity)
			.expect("the update contract is realised");

		assert_eq!(Each.Surface, Substitute::Type::Surface::Registration);

		assert_eq!(
			Each.ProviderModule,
			"vs/workbench/services/update/common/CELUpdateService.js"
		);
	}

	assert!(matches!(
		Substitute::Materialize::Fn(
			Realised
				.iter()
				.find(|Each| Each.Identity == "Rest.TelemetryService")
				.expect("telemetry")
		),
		Substitute::Type::Materialization::Ok { .. }
	));

	assert!(matches!(
		Substitute::Materialize::Fn(
			Realised
				.iter()
				.find(|Each| Each.Identity == "Rest.ExtensionGalleryService")
				.expect("gallery")
		),
		Substitute::Type::Materialization::Ok { .. }
	));
}

/// Write one fixture module, creating its parent directories.
fn Write(Root:&std::path::Path, Module:&str, Text:&str) {
	let Path = Root.join(Module);

	std::fs::create_dir_all(Path.parent().expect("the module has a directory"))
		.expect("the directory is creatable");

	std::fs::write(&Path, Text).expect("the module is written");
}

/// `Substitute::Install` places the providers, copies the upstream gallery
/// module, writes the re-exports and is idempotent.
#[test]
fn InstallWritesProvidersAndReplacesOnce() {
	let Root = std::env::temp_dir()
		.join(format!("rest-substitute-install-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	Write(
		&Root,
		"vs/platform/telemetry/common/telemetryService.js",
		"export class TelemetryService {}\n",
	);

	Write(
		&Root,
		"vs/platform/extensionManagement/common/extensionGalleryService.js",
		"export class AbstractExtensionGalleryService {}\n",
	);

	Write(
		&Root,
		"vs/workbench/services/update/electron-browser/updateService.js",
		"// upstream desktop update service\n",
	);

	Write(
		&Root,
		"vs/workbench/services/update/browser/updateService.js",
		"// upstream browser update service\n",
	);

	let First = Substitute::Install::Fn(&Root, false);

	assert!(First.Refused.is_empty(), "{:?}", First.Refused);

	assert!(!First.Written.is_empty());

	let Telemetry = std::fs::read_to_string(
		Root.join("vs/platform/telemetry/common/CELTelemetryService.js"),
	)
	.expect("the telemetry provider is written");

	assert!(Telemetry.contains(Substitute::Install::TelemetryMarker));

	assert!(Telemetry.contains("customEndpointTelemetry:publicLog"));

	let TelemetryOriginal = std::fs::read_to_string(
		Root.join("vs/platform/telemetry/common/telemetryService.js"),
	)
	.expect("the telemetry re-export is written");

	assert!(TelemetryOriginal.contains("CELTelemetryService.js"));

	assert!(TelemetryOriginal.contains("TelemetryService"));

	let Native = std::fs::read_to_string(Root.join(
		"vs/platform/extensionManagement/common/\
			 CELNativeExtensionGalleryService.js",
	))
	.expect("the upstream gallery module is copied");

	assert_eq!(Native, "export class AbstractExtensionGalleryService {}\n");

	let Gallery =
		std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/CELGalleryService.js",
		))
		.expect("the gallery provider is written");

	assert!(Gallery.contains(Substitute::Install::GalleryMarker));

	assert!(Gallery.contains("extensions:search"));

	assert!(Gallery.contains("CELNativeExtensionGalleryService.js"));

	let GalleryOriginal = std::fs::read_to_string(Root.join(
		"vs/platform/extensionManagement/common/extensionGalleryService.js",
	))
	.expect("the gallery re-export is written");

	assert!(GalleryOriginal.contains("CELGalleryService.js"));

	assert!(
		GalleryOriginal.contains("ExtensionGalleryServiceWithNoStorageService")
	);

	let Update = std::fs::read_to_string(Root.join(
		"vs/workbench/services/update/electron-browser/updateService.js",
	))
	.expect("the desktop update provider is written");

	assert!(Update.contains(Substitute::Install::UpdateMarker));

	for Verb in [
		"update:checkForUpdates",
		"update:downloadUpdate",
		"update:applyUpdate",
		"update:quitAndInstall",
		"update:isLatestVersion",
		"update:_applySpecificUpdate",
	] {
		assert!(
			Update.contains(Verb),
			"the update provider wires {Verb}"
		);
	}

	assert!(Update.contains("IUpdateService"));

	assert!(Update.contains("registerSingleton"));

	assert_eq!(
		std::fs::read_to_string(
			Root.join("vs/workbench/services/update/browser/updateService.js")
		)
		.expect("the browser update provider is written"),
		Update
	);

	let Second = Substitute::Install::Fn(&Root, false);

	assert!(Second.Refused.is_empty(), "{:?}", Second.Refused);

	assert!(
		Second.Written.is_empty(),
		"the second run is a no-op: {:?}",
		Second.Written
	);

	let _ = std::fs::remove_dir_all(&Root);
}
