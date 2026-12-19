//! # Test::SubstituteSelect: a contract owns one module, by name
//!
//! ## What this is
//!
//! The module matching of `Substitute::Select`: exact identity, a path that
//! ends with the contract's module, backslashes, and the three answers.
//!
//! ## Why it exists
//!
//! The regex this replaces could match a path it was never meant to: a
//! suffix test on `mainProcessService.js` also matches
//! `notTheMainProcessService.js` only if the separator is not part of the
//! pattern, and the retired pattern had no leading separator. The tests below
//! pin the boundary to a path segment.
//!
//! ## What it refuses
//!
//! - A match by substring: `.../otherMainProcessService.js` must not select the
//!   contract for `.../mainProcessService.js`.
//! - An ambiguity resolved by order: two contracts naming one module report
//!   both identities.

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

/// The two contracts already declared.
fn Contracts() -> Vec<Substitute::Type::Substitution> {
	Substitute::Contract::Registry()
}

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

#[test]
fn SimilarSuffixIsNotASelection() {
	let Registry = Contracts();

	let Outcome = Substitute::Select::Fn(
		&Registry,
		"vs/platform/ipc/electron-browser/otherMainProcessService.js",
	);

	assert_eq!(Outcome, Substitute::Select::Selection::None);
}

#[test]
fn UnrelatedModuleIsNotASelection() {
	let Registry = Contracts();

	let Outcome =
		Substitute::Select::Fn(&Registry, "vs/editor/common/model.js");

	assert_eq!(Outcome, Substitute::Select::Selection::None);
}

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
