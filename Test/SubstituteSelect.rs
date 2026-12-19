//! # Test::SubstituteSelect: a contract owns one module, by name
//!
//! ## Contract
//!
//! - `Substitute::Select::Fn(<Contracts>, <Module>) -> Selection`: an exact
//!   module identity, an emitted path ending in the contract's module, a
//!   backslash path and a leading `./` each select `Selection::One` with the
//!   expected identity.
//! - Refuses a substring match: `otherMainProcessService.js` and an unrelated
//!   module select `Selection::None` (mechanism: segment-boundary match).
//! - Refuses an ambiguity resolved by order: two contracts naming one module
//!   select `Selection::Ambiguous { Identities }` listing both identities
//!   (mechanism: `match` on the match count).
//! - `MUST` normalise backslashes and a leading `./` before comparison
//!   (mechanism: `Selection::One` assertions).
//!
//! ## Limits
//!
//! - Tests selection against the declared registry plus one synthetic second
//!   contract; `Select::ForServices` is not exercised here.
//! - Does not test a contract whose `OriginalModule` is absent from the
//!   registry.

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

/// The contracts the registry declares.
fn Contracts() -> Vec<Substitute::Type::Substitution> {
	Substitute::Contract::Registry()
}

/// An exact module identity selects its contract.
#[test]
fn ExactIdentityIsSelected() {
	let Registry = Contracts();

	match Substitute::Select::Fn(
		&Registry,
		"vs/platform/ipc/electron-browser/mainProcessService.js",
	) {
		Substitute::Select::Selection::One(Each) => {
			assert_eq!(Each.Identity, "Rest.ElectronIPCMainProcessService");
		},

		Other => {
			panic!("expected one contract, got {:?}", Other);
		},
	}
}

/// An emitted path ending in the contract's module selects it.
#[test]
fn EmittedPathIsSelectedByItsTail() {
	let Registry = Contracts();

	match Substitute::Select::Fn(
		&Registry,
		"Target/Static/Application/vs/platform/ipc/electron-browser/\
		 mainProcessService.js",
	) {
		Substitute::Select::Selection::One(Each) => {
			assert_eq!(Each.Identity, "Rest.ElectronIPCMainProcessService");
		},

		Other => {
			panic!("expected one contract, got {:?}", Other);
		},
	}
}

/// A backslash path selects the contract after normalisation.
#[test]
fn BackslashPathIsSelected() {
	let Registry = Contracts();

	match Substitute::Select::Fn(
		&Registry,
		"vs\\platform\\ipc\\electron-browser\\mainProcessService.js",
	) {
		Substitute::Select::Selection::One(Each) => {
			assert_eq!(Each.Identity, "Rest.ElectronIPCMainProcessService");
		},

		Other => {
			panic!("expected one contract, got {:?}", Other);
		},
	}
}

/// A leading `./` is ignored before matching.
#[test]
fn LeadingDotSlashIsIgnored() {
	let Registry = Contracts();

	match Substitute::Select::Fn(
		&Registry,
		"./vs/workbench/services/sharedProcess/electron-browser/\
		 sharedProcessService.js",
	) {
		Substitute::Select::Selection::One(Each) => {
			assert_eq!(Each.Identity, "Rest.SharedProcessService");
		},

		Other => {
			panic!("expected one contract, got {:?}", Other);
		},
	}
}

/// A path ending in a longer name is not selected.
#[test]
fn SimilarSuffixIsNotASelection() {
	let Registry = Contracts();

	let Outcome = Substitute::Select::Fn(
		&Registry,
		"vs/platform/ipc/electron-browser/otherMainProcessService.js",
	);

	assert_eq!(Outcome, Substitute::Select::Selection::None);
}

/// An unrelated module selects nothing.
#[test]
fn UnrelatedModuleIsNotASelection() {
	let Registry = Contracts();

	let Outcome =
		Substitute::Select::Fn(&Registry, "vs/editor/common/model.js");

	assert_eq!(Outcome, Substitute::Select::Selection::None);
}

/// Two contracts naming one module report both identities as ambiguous.
#[test]
fn TwoContractsForOneModuleAreAmbiguous() {
	let Mutated = vec![
		Substitute::Contract::ElectronIPCMainProcessService(),
		Substitute::Type::Substitution {
			Identity:"Test.Second".to_string(),

			OriginalModule:"vs/platform/ipc/electron-browser/\
			                mainProcessService.js"
				.to_string(),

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

	match Substitute::Select::Fn(
		&Mutated,
		"vs/platform/ipc/electron-browser/mainProcessService.js",
	) {
		Substitute::Select::Selection::Ambiguous { Identities } => {
			assert_eq!(
				Identities,
				vec![
					"Rest.ElectronIPCMainProcessService".to_string(),
					"Test.Second".to_string(),
				]
			);
		},

		Other => {
			panic!("expected an ambiguity, got {:?}", Other);
		},
	}
}
