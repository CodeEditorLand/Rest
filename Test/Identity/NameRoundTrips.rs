//! # Test::Identity::NameRoundTrips: a handle resolves back to the name it was minted for

/// A handle resolves back to the name it was minted for.
#[test]
pub fn Fn() {
	let mut Snapshot = Identity::Snapshot::IdentitySnapshotRow::New();

	let Handle = Snapshot.Module("vs/a.js");

	assert_eq!(Snapshot.Module.Name(Handle.0), Some("vs/a.js"));
}

use LibraryRest::Identity;
