//! # Test::Identity::SpacesAreSeparateSequences: module and resource spaces mint from separate sequences, and an index past a space is not resolved

/// Module and resource spaces mint from separate sequences, and an index
/// past a space is not resolved.
#[test]
pub fn Fn() {
	let mut Snapshot = Identity::Snapshot::IdentitySnapshotRow::New();

	let Module = Snapshot.Module("shared-name");

	let Resource = Snapshot.Resource("shared-name");

	// Each space mints from its own sequence, so the same name has the same
	// index in both. The handles are distinct types; the indexes are not.
	assert_eq!(Module.0, Resource.0);

	assert_eq!(Snapshot.Resource.Name(Resource.0), Some("shared-name"));

	// An index beyond a space's length is not resolved.
	assert_eq!(Snapshot.Resource.Name(9), None);
}

use LibraryRest::Identity;
