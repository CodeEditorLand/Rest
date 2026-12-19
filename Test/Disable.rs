//! # Test::Disable: a selected subject owns a module, not a filename list
//!
//! ## What this is
//!
//! `Disable::Fn` over the witness selections and over a caller-supplied one:
//! the inert body, the marker, the segment boundary, and a module a derived
//! selection owns but the witness does not.
//!
//! ## Why it exists
//!
//! The point of the change is that the compiler no longer decides *what* to
//! disable. `SelectionOwnsItsModuleOnly` drives the mechanism with a selection
//! a caller assembled, which is the shape a Maintain projection has.
//!
//! ## What it refuses
//!
//! - A suffix match without a segment boundary: `vendor/update.contribution.js`
//!   is not the upstream contribution.
//! - A second disable that rewrites the body again.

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

use Rest::Disable;

/// The witness selections, as the migration compares against.
fn Witness() -> Vec<Disable::Selection> { Disable::Witness() }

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

#[test]
fn SelectionOwnsItsModuleOnly() {
	let Selections = vec![Disable::Selection {
		Subject:Disable::Subject::Contribution("workbench.contrib.example"),

		Module:"workbench/contrib/example/browser/example.contribution.js",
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
