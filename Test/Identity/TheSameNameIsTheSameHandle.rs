//! # Test::Identity::TheSameNameIsTheSameHandle: the same name returns the same handle and adds one name to the space

/// The same name returns the same handle and adds one name to the space.
#[test]
pub fn Fn() {
	let mut Snapshot = Identity::Snapshot::IdentitySnapshotRow::New();

	assert_eq!(Snapshot.Module("vs/a.js"), Snapshot.Module("vs/a.js"));

	assert_eq!(Snapshot.Module.Len(), 1);
}

use LibraryRest::Identity;
