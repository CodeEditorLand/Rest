//! # Test::Disable: the list is the decision, the path segment is the match
//!
//! ## What this is
//!
//! `Disable::Fn` over the six contribution modules, an unrelated module, a
//! path that only shares a tail, and an already-disabled body.
//!
//! ## Why it exists
//!
//! A suffix test without a segment boundary would disable
//! `vendor/update.contribution.js` in any tree that happened to contain it.
//! `TailWithoutSegmentIsNotOwned` is that boundary made explicit.
//!
//! ## What it refuses
//!
//! - An assertion on the count alone: each segment is exercised.
//! - A second disable that rewrites the body again: the marker must win.

use Library::Disable;

#[test]
fn EverySegmentIsDisabled() {
	for Each in Disable::Segments() {
		let Module = format!("Target/Static/Application/vs/{}", Each);

		assert_eq!(
			Disable::Fn(&Module, "export function register() {}\n"),
			Disable::Outcome::Disabled(Disable::Body.to_string()),
			"{}",
			Each
		);
	}
}

#[test]
fn ExactSegmentIsDisabled() {
	assert_eq!(
		Disable::Fn(
			"workbench/contrib/update/browser/update.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::Disabled(Disable::Body.to_string())
	);
}

#[test]
fn TailWithoutSegmentIsNotOwned() {
	assert_eq!(
		Disable::Fn(
			"vendor/update.contribution.js",
			"export function register() {}\n"
		),
		Disable::Outcome::NotOwned
	);
}

#[test]
fn UnrelatedModuleIsNotOwned() {
	assert_eq!(
		Disable::Fn(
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
			"vs\\workbench\\contrib\\issue\\browser\\issue.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::Disabled(Disable::Body.to_string())
	);
}
