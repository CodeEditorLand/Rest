//! # Test::ExtensionPoint: the extracted names match the committed registry
//!
//! ## Contract
//!
//! - Suite over `Prerequisite::ExtensionPoint::Fn(<Root>/src/vs)`: the
//!   extracted names equal the committed `extensionPoints.json` names and
//!   `Unresolved` is zero.
//! - `MUST NOT` compare against a list this code produced: the expectation is
//!   read from the committed file (mechanism: `read_to_string` of the
//!   repository file).
//! - Refuses a silent partial pass: the unresolved count is reported in the
//!   failure message and asserted separately (mechanism: `assert_eq`).
//!
//! ## Limits
//!
//! - Depends on the pinned Editor tree and the committed
//!   `extensionPoints.json`.
//! - Parses the committed file by splitting on quotes, so its shape is assumed
//!   to be a JSON array of strings.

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

use std::path::PathBuf;

use bbtree::unsync::BBTreeSet;
use LibraryRest::Prerequisite::ExtensionPoint;

/// The vendored upstream repository this crate compiles.
fn Upstream() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor")
}

/// The extracted extension-point names equal the committed registry and
/// resolve every descriptor.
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
	let Expected:BBTreeSet<String> = Committed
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
