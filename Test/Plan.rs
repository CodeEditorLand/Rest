//! # Test::Plan: order is a consequence of declared effects
//!
//! ## Contract
//!
//! - Suite over `Plan::Fn(<Passes>) -> Result<Vec<Vec<String>>, Refusal>`:
//!   independent passes share a wave, a declared `After` edge splits waves, a
//!   declared order resolves a write conflict, and the same input plans the
//!   same waves.
//! - `MUST` refuse a duplicate identity as `Duplicate(<Identity>)`, a missing
//!   predecessor as `MissingPredecessor { Pass, Predecessor }`, a cycle as
//!   `Cycle(<Identities>)` and an unordered write conflict as
//!   `UnorderedConflict { Left, Right, Resources }` (mechanism:
//!   `Result`/`match`).
//! - `MUST` compare waves as sets of identities, so a deterministic reorder
//!   inside a wave still passes and a dropped pass fails (mechanism: `Wave` /
//!   `Names`).
//!
//! ## Limits
//!
//! - Uses synthetic pass sets with resource names only; no real module or
//!   resource is touched.
//! - Does not assert the order of identities inside a wave, only set
//!   membership.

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

use bbtree::unsync::BBTreeSet;
use Rest::Plan;

/// A pass with one resource read and one written.
fn Pass(
	Identity:&str,

	After:&[&str],

	Reads:&[&str],

	Writes:&[&str],
) -> Plan::Pass {
	Plan::Pass {
		After:After.iter().map(|Each| Each.to_string()).collect(),

		Identity:Identity.to_string(),

		Reads:Reads.iter().map(|Each| Each.to_string()).collect(),

		Writes:Writes.iter().map(|Each| Each.to_string()).collect(),
	}
}

/// A wave, as a set of identities.
fn Wave(Each:&[impl AsRef<str>]) -> BBTreeSet<String> {
	Each.iter().map(|Each| Each.as_ref().to_string()).collect()
}

/// A planned wave, as the same set.
fn Names(Each:&[String]) -> BBTreeSet<String> { Each.iter().cloned().collect() }

/// Two passes with disjoint resources share one wave.
#[test]
fn IndependentPassesShareOneWave() {
	let Waves = Plan::Fn(&[
		Pass("A", &[], &["X"], &["Y"]),
		Pass("B", &[], &["Z"], &["W"]),
	])
	.expect("disjoint passes plan");

	assert_eq!(Waves, vec![vec!["A".to_string(), "B".to_string()]]);
}

/// A declared `After` edge puts the predecessor in an earlier wave.
#[test]
fn DeclaredEdgeSplitsWaves() {
	let Waves = Plan::Fn(&[
		Pass("A", &[], &["X"], &["Y"]),
		Pass("B", &["A"], &["Y"], &["Z"]),
	])
	.expect("an ordered pair plans");

	assert_eq!(Waves.len(), 2);

	assert_eq!(Names(&Waves[0]), Wave(&["A"]));

	assert_eq!(Names(&Waves[1]), Wave(&["B"]));
}

/// Two passes with the same identity are refused as `Duplicate`.
#[test]
fn DuplicateIsRefused() {
	let Outcome =
		Plan::Fn(&[Pass("A", &[], &[], &[]), Pass("A", &[], &[], &[])]);

	assert_eq!(Outcome, Err(Plan::Refusal::Duplicate("A".to_string())));
}

/// A pass naming an undeclared predecessor is refused with both identities.
#[test]
fn MissingPredecessorIsRefused() {
	let Outcome = Plan::Fn(&[Pass("A", &["Ghost"], &[], &[])]);

	assert_eq!(
		Outcome,
		Err(Plan::Refusal::MissingPredecessor {
			Pass:"A".to_string(),

			Predecessor:"Ghost".to_string(),
		})
	);
}

/// Two passes that order each other are refused as `Cycle` with both
/// identities.
#[test]
fn CycleIsRefused() {
	let Outcome =
		Plan::Fn(&[Pass("A", &["B"], &[], &[]), Pass("B", &["A"], &[], &[])]);

	match Outcome {
		Err(Plan::Refusal::Cycle(Each)) => {
			let Names:BBTreeSet<String> = Each.into_iter().collect();

			assert_eq!(Names, Wave(&["A", "B"]));
		},

		_ => {
			panic!("a cycle must be refused");
		},
	}
}

/// Two unordered writers of one resource are refused with the overlapping
/// resource named.
#[test]
fn UnorderedWriteConflictIsRefused() {
	let Outcome =
		Plan::Fn(&[Pass("A", &[], &[], &["Y"]), Pass("B", &[], &[], &["Y"])]);

	match Outcome {
		Err(Plan::Refusal::UnorderedConflict { Left, Right, Resources }) => {
			assert_eq!(Left, "A");

			assert_eq!(Right, "B");

			assert_eq!(Resources, Wave(&["Y"]));
		},

		_ => {
			panic!("two unordered writers must be refused");
		},
	}
}

/// A declared order resolves a write conflict into two waves.
#[test]
fn OrderedWriteConflictIsAllowed() {
	let Waves = Plan::Fn(&[
		Pass("A", &[], &[], &["Y"]),
		Pass("B", &["A"], &[], &["Y"]),
	])
	.expect("a declared order resolves the conflict");

	assert_eq!(Waves.len(), 2);
}

/// The same pass set plans the same waves.
#[test]
fn SameInputSameWaves() {
	let Input = [
		Pass("A", &[], &["X"], &["Y"]),
		Pass("B", &["A"], &["Y"], &["Z"]),
		Pass("C", &[], &["Q"], &["R"]),
	];

	assert_eq!(Plan::Fn(&Input), Plan::Fn(&Input));
}
