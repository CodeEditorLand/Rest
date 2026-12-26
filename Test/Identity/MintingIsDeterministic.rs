/// Two snapshots minted from the same name sequence compare equal.
#[test]
pub fn Fn() {

	let mut First = Identity::Snapshot::Struct::New();

	let mut Second = Identity::Snapshot::Struct::New();

	for Each in ["a.js", "b.js", "c.js"] {
		assert_eq!(First.Module(Each), Second.Module(Each));
	}

	assert_eq!(First, Second);
}

use LibraryRest::Identity;
