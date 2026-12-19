//! # Test::Identity: handles are deterministic, space-local and four bytes
//!
//! ## Contract
//!
//! - Suite over `Identity::Snapshot`: two snapshots minted from the same name
//!   sequence compare handle by handle, the same name returns the same handle,
//!   `Module.Name(handle)` round-trips, and each ID type is four bytes.
//! - `MUST` mint the module and resource spaces from separate sequences: the
//!   same name gets the same index in both and the handles are distinct types
//!   (mechanism: `ModuleID`/`ResourceID` newtypes).
//! - `MUST` resolve an index beyond a space's length to `None` (mechanism:
//!   `Option`).
//!
//! ## Limits
//!
//! - Does not test `OperationID` or `SymbolID` minting, only their size.
//! - Does not exercise a cross-space lookup: the two handle types do not unify,
//!   so only `Space::Name` with a raw index is tested.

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

/// Two snapshots minted from the same name sequence compare equal.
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

/// The same name returns the same handle and adds one name to the space.
#[test]
fn TheSameNameIsTheSameHandle() {
	let mut Snapshot = Identity::Snapshot::New();

	let A = Snapshot.Module("vs/a.js");

	let B = Snapshot.Module("vs/a.js");

	assert_eq!(A, B);

	assert_eq!(Snapshot.Module.Len(), 1);
}

/// A handle resolves back to the name it was minted for.
#[test]
fn NameRoundTrips() {
	let mut Snapshot = Identity::Snapshot::New();

	let Handle = Snapshot.Module("vs/a.js");

	assert_eq!(Snapshot.Module.Name(Handle.0), Some("vs/a.js"));
}

/// Module and resource spaces mint from separate sequences, and an index
/// past a space is not resolved.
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

/// Every handle type is four bytes wide.
#[test]
fn AHandleIsFourBytes() {
	assert_eq!(std::mem::size_of::<Identity::ModuleID>(), 4);

	assert_eq!(std::mem::size_of::<Identity::OperationID>(), 4);

	assert_eq!(std::mem::size_of::<Identity::ResourceID>(), 4);

	assert_eq!(std::mem::size_of::<Identity::SymbolID>(), 4);
}
