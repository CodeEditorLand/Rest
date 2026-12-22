//! # Test::Disable: a selected subject owns a module, not a filename list
//!
//! ## Contract
//!
//! - Suite over `Disable::Fn(&[Selection], <Module>, <Text>) -> Outcome`: every
//!   witness module is disabled to `Disable::Body`, every witness selection
//!   names a non-empty subject, a caller-supplied selection owns only its
//!   module, backslash paths are normalised, and an already-disabled body
//!   reports `AlreadyDisabled`.
//! - Refuses a suffix match without a segment boundary:
//!   `vendor/update.contribution.js` is `NotOwned` (mechanism: segment-boundary
//!   match).
//! - Refuses a second disable: an already-disabled body is not rewritten
//!   (mechanism: `Outcome::AlreadyDisabled`).
//!
//! ## Limits
//!
//! - Uses string fixtures only; it does not write or read files.
//! - Exercises the witness selections and one synthetic caller selection, not
//!   every possible subject or module.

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

use LibraryRest::Disable;

/// The witness selections, as the migration compares against.
fn Witness() -> Vec<Disable::Selection> { Disable::Witness() }

/// Every module named by the witness selections is disabled to the inert body.
#[test]
fn EveryWitnessModuleIsDisabled() {
	for Each in Witness() {
		let Module = format!("Target/Static/Application/vs/{}", Each.Module);

		assert_eq!(
			Disable::Fn(&Witness(), &Module, "export function register() {}\n"),
			Disable::Outcome::Disabled(Disable::Body.to_string()),
			"{}",
			Each.Module
		);
	}
}

/// Every witness selection carries a non-empty capability or contribution
/// subject name.
#[test]
fn EveryWitnessSelectionNamesASubject() {
	for Each in Witness() {
		match Each.Subject {
			Disable::Subject::Capability(Name) => {
				assert!(!Name.is_empty());
			},

			Disable::Subject::Contribution(Name) => {
				assert!(!Name.is_empty());
			},
		}
	}
}

/// A caller-supplied selection disables its own module and leaves another
/// module `NotOwned`.
#[test]
fn SelectionOwnsItsModuleOnly() {
	let Selections = vec![Disable::Selection {
		Subject:Disable::Subject::Contribution(
			"workbench.contrib.example".to_string(),
		),

		Module:"workbench/contrib/example/browser/example.contribution.js"
			.to_string(),
	}];

	assert_eq!(
		Disable::Fn(
			&Selections,
			"vs/workbench/contrib/example/browser/example.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::Disabled(Disable::Body.to_string())
	);

	assert_eq!(
		Disable::Fn(
			&Selections,
			"vs/workbench/contrib/update/browser/update.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::NotOwned,
		"a module the caller did not select is left alone"
	);
}

/// A path ending in the same file name without a segment boundary is
/// `NotOwned`.
#[test]
fn TailWithoutSegmentIsNotOwned() {
	assert_eq!(
		Disable::Fn(
			&Witness(),
			"vendor/update.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::NotOwned
	);
}

/// A module no selection names is `NotOwned`.
#[test]
fn UnrelatedModuleIsNotOwned() {
	assert_eq!(
		Disable::Fn(
			&Witness(),
			"vs/workbench/contrib/search/browser/search.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::NotOwned
	);
}

/// A module already holding the inert body reports `AlreadyDisabled`.
#[test]
fn AlreadyDisabledIsNotRewritten() {
	assert_eq!(
		Disable::Fn(
			&Witness(),
			"vs/workbench/contrib/update/browser/update.contribution.js",
			Disable::Body,
		),
		Disable::Outcome::AlreadyDisabled
	);
}

/// A backslash-separated module path is normalised and owned.
#[test]
fn BackslashPathIsNormalised() {
	assert_eq!(
		Disable::Fn(
			&Witness(),
			"vs\\workbench\\contrib\\issue\\browser\\issue.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::Disabled(Disable::Body.to_string())
	);
}
