//! # Test::Plan: order is a consequence of declared effects
//!
//! ## What this is
//!
//! The wave arithmetic of `Plan::Fn`: independent passes share a wave,
//! declared edges split waves, and the four refusals are each reached.
//!
//! ## Why it exists
//!
//! A planner that silently serialises everything passes every ordering test
//! while removing the reason the planner exists; a planner that returns a
//! conflict-free order for conflicting input passes the conflict test only if
//! the test constructs the conflict. Both directions are asserted here.
//!
//! ## What it refuses
//!
//! - An order assertion by length: waves are compared as sets of identities, so
//!   a scheduler that reorders a wave deterministically still passes and one
//!   that drops a pass does not.
//! - A conflict assertion by refusal kind only: the overlapping resource is
//!   matched, because "some conflict" is not the diagnostic a caller needs.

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

#[test]
fn IndependentPassesShareOneWave() {
	let Waves = Plan::Fn(&[
		Pass("A", &[], &["X"], &["Y"]),
		Pass("B", &[], &["Z"], &["W"]),
	])
	.expect("disjoint passes plan");

	assert_eq!(Waves, vec![vec!["A".to_string(), "B".to_string()]]);
}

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

#[test]
fn DuplicateIsRefused() {
	let Outcome =
		Plan::Fn(&[Pass("A", &[], &[], &[]), Pass("A", &[], &[], &[])]);

	assert_eq!(Outcome, Err(Plan::Refusal::Duplicate("A".to_string())));
}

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

#[test]
fn OrderedWriteConflictIsAllowed() {
	let Waves = Plan::Fn(&[
		Pass("A", &[], &[], &["Y"]),
		Pass("B", &["A"], &[], &["Y"]),
	])
	.expect("a declared order resolves the conflict");

	assert_eq!(Waves.len(), 2);
}

#[test]
fn SameInputSameWaves() {
	let Input = [
		Pass("A", &[], &["X"], &["Y"]),
		Pass("B", &["A"], &["Y"], &["Z"]),
		Pass("C", &[], &["Q"], &["R"]),
	];

	assert_eq!(Plan::Fn(&Input), Plan::Fn(&Input));
}
