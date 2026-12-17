//! # Rest::Test::Notice: what Rest announces and what it answers when polled
//!
//! ## What this is
//!
//! Expands the Notice macro and reads the generated constants and `Poll`:
//! `Notice::Element == "Rest"`, `Notice::Needs` empty, an absent store refused
//! with a message naming the store, and a real `Target/Knowledge.redb` polled
//! as always ready (skipped when no store exists).
//!
//! ## What it refuses
//!
//! - Treating an absent store as "no artefacts": the refusal assertion fails.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::path::{Path, PathBuf};

/// The store this workspace writes during development.
fn Store() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../..")
		.join("Target")
		.join("Knowledge.redb")
}

#[test]
fn rest_announces_itself_and_needs_nothing() {
	assert_eq!(Library::Notice::Element, "Rest");

	// The pinned upstream source is an input, not an artefact another Element
	// publishes, so Rest waits for nobody.
	assert!(Library::Notice::Needs.is_empty());
}

#[test]
fn an_absent_store_is_refused_not_answered() {
	let Fault =
		Library::Notice::Poll(Path::new("/definitely/not/a/store.redb"))
			.unwrap_err();

	// "No store" and "no artefacts" are different answers, and only one of them
	// means the Element may proceed.
	assert!(
		Fault.contains("store absent"),
		"expected a refusal naming the store, got: {Fault}"
	);
}

#[test]
fn a_real_store_is_polled() {
	let At = Store();

	if !At.is_file() {
		// No store has been written in this checkout; the refusal above is the
		// whole contract that can be checked without one.
		return;
	}

	let Readiness = Library::Notice::Poll(&At).expect("the store is readable");

	assert!(
		Readiness.Ready,
		"Rest needs nothing, so it is always ready: {Readiness:?}"
	);

	assert!(Readiness.Waiting.is_empty());
}
