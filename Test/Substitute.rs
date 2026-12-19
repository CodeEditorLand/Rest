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
//!   produces identical results; nine export-surface contracts materialise and
//!   one registration-surface contract refuses (mechanism: `assert_eq!`).
//! - `EveryMovedContractKeepsItsPlacement`: six moved contracts keep their
//!   expected specifier.
//! - `ContractsAreCheckedAgainstThePinnedSource`: `Contract::Witness` over the
//!   pinned Editor reports the two update contracts absent and finds at least
//!   one contract present.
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

use Rest::Substitute;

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
	let Specifier = Substitute::Materialize::Specifier(
		"vs/platform/ipc/electron-browser/mainProcessService.js",
		"vs/platform/ipc/electron-browser/TauriMainProcessService.js",
	);

	assert_eq!(Specifier, Some("./TauriMainProcessService.js".to_string()));
}

/// A provider in another tree yields a parent-relative specifier.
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

/// Backslashes in the original module are normalised before computing the
/// specifier.
#[test]
fn BackslashIdentityIsNormalised() {
	let Specifier = Substitute::Materialize::Specifier(
		"vs\\platform\\ipc\\mainProcessService.js",
		"vs/platform/ipc/Tauri.js",
	);

	assert_eq!(Specifier, Some("./Tauri.js".to_string()));
}

/// An original module with no directory yields `None`.
#[test]
fn NoDirectoryIsRefused() {
	let Specifier = Substitute::Materialize::Specifier(
		"mainProcessService.js",
		"vs/platform/ipc/TauriMainProcessService.js",
	);

	assert_eq!(Specifier, None);
}

/// A provider outside the module root yields `None`.
#[test]
fn ProviderOutsideRootIsRefused() {
	let Specifier = Substitute::Materialize::Specifier("vs/a.js", "other/b.js");

	assert_eq!(Specifier, None);
}

/// A renamed export is re-exported as `Provider as Original`.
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

/// A same-name export is re-exported bare and the default is forwarded.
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

/// An empty original module is refused with its reason.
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

/// A substitution with no exports is refused with its reason.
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

/// Two registry materialisations are equal: nine export contracts materialise
/// and one registration contract refuses.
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

/// Each moved contract materialises with its expected relative specifier.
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

/// Every registry contract has a non-empty `Service` token.
#[test]
fn EveryContractNamesAService() {
	for Each in Substitute::Contract::Registry() {
		assert!(!Each.Service.is_empty(), "{}", Each.Identity);
	}
}
