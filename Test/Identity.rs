//! # Test::Identity: handles are stable, local and unforgeable
//!
//! ## What this is
//!
//! `Identity::Snapshot` over the four spaces: deterministic minting, name
//! round-trip, space isolation, and the fact that a handle is four bytes.
//!
//! ## Why it exists
//!
//! A handle that is minted in map-iteration order is not deterministic, and a
//! handle that resolves in the wrong space turns a resource into a module
//! without any error. Both are silent; the tests below are not.
//!
//! ## What it refuses
//!
//! - A determinism claim without a second snapshot: two snapshots are built
//!   from the same name sequence and compared handle by handle.
//! - A cross-space lookup that "works": a module handle must not name a
//!   resource.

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

use Rest::Identity;

#[test]
fn MintingIsDeterministic() {
	let Names = ["a.js", "b.js", "c.js"];

	let mut First = Identity::Snapshot::New();

	let mut Second = Identity::Snapshot::New();

	for Each in Names {
		assert_eq!(First.Module(Each), Second.Module(Each));
	}

	assert_eq!(First, Second);
}

#[test]
fn TheSameNameIsTheSameHandle() {
	let mut Snapshot = Identity::Snapshot::New();

	let A = Snapshot.Module("vs/a.js");

	let B = Snapshot.Module("vs/a.js");

	assert_eq!(A, B);

	assert_eq!(Snapshot.Module.Len(), 1);
}

#[test]
fn NameRoundTrips() {
	let mut Snapshot = Identity::Snapshot::New();

	let Handle = Snapshot.Module("vs/a.js");

	assert_eq!(Snapshot.Module.Name(Handle.0), Some("vs/a.js"));
}

#[test]
fn SpacesAreSeparateSequences() {
	let mut Snapshot = Identity::Snapshot::New();

	let Module = Snapshot.Module("shared-name");

	let Resource = Snapshot.Resource("shared-name");

	// Each space mints from its own sequence, so the same name has the same
	// index in both. The handles are distinct types; the indexes are not.
	assert_eq!(Module.0, Resource.0);

	assert_eq!(Snapshot.Resource.Name(Resource.0), Some("shared-name"));

	// An index beyond a space's length is not resolved.
	assert_eq!(Snapshot.Resource.Name(9), None);
}

#[test]
fn AHandleIsFourBytes() {
	assert_eq!(std::mem::size_of::<Identity::ModuleID>(), 4);

	assert_eq!(std::mem::size_of::<Identity::OperationID>(), 4);

	assert_eq!(std::mem::size_of::<Identity::ResourceID>(), 4);

	assert_eq!(std::mem::size_of::<Identity::SymbolID>(), 4);
}
