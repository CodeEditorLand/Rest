//! # Test::ExtensionPoint: the extracted names match the committed registry
//!
//! ## What this is
//!
//! Walks the vendored editor's `src/vs` for `registerExtensionPoint` calls and
//! compares the names with the file Microsoft commits.
//!
//! ## Why it exists
//!
//! The committed `extensionPoints.json` is the output of upstream's own
//! generator, so it is ground truth: a missing name is a real gap, and an extra
//! name is a real false positive. Neither can hide behind "it produced a list".
//!
//! ## What it refuses
//!
//! - A comparison against a list this code produced: the expectation is read
//!   from the repository, never from the pass under test.
//! - A silent partial pass: the unresolved count is reported in the failure
//!   message, so a gap names its cause.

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

use std::{collections::BTreeSet, path::PathBuf};

use Rest::Prerequisite::ExtensionPoint;

/// The vendored upstream repository this crate compiles.
fn Upstream() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor")
}

#[test]
fn ExtractsTheCommittedNames() {
	let Root = Upstream();

	let Found =
		ExtensionPoint::Fn(&Root.join("src/vs")).expect("the tree is walked");

	let Committed = std::fs::read_to_string(Root.join(
		"src/vs/workbench/services/extensions/common/extensionPoints.json",
	))
	.expect("the committed registry is readable");

	// The committed file is a JSON array of strings; its members are the
	// expectation, and nothing else in it carries a quoted identifier.
	let Expected:BTreeSet<String> = Committed
		.split('"')
		.skip(1)
		.step_by(2)
		.map(|Each| Each.to_string())
		.filter(|Each| !Each.is_empty() && *Each != "[]")
		.collect();

	let Missing:Vec<String> =
		Expected.difference(&Found.Names).cloned().collect();

	let Extra:Vec<String> =
		Found.Names.difference(&Expected).cloned().collect();

	assert!(
		Missing.is_empty() && Extra.is_empty(),
		"missing {:?}; extra {:?}; unresolved {} descriptor(s)",
		Missing,
		Extra,
		Found.Unresolved
	);

	// Set equality alone would accept a pass that resolved nothing and found
	// every name some other way. The unresolved count is the coverage claim,
	// so it is asserted separately rather than only appearing in a failure.
	assert_eq!(
		Found.Unresolved, 0,
		"every descriptor was resolved, not merely outnumbered"
	);
}
