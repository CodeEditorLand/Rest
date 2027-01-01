//! # Identity::Snapshot::New: an empty snapshot

impl Snapshot {

	/// An empty snapshot.
	pub fn New() -> Snapshot { Snapshot::default() }
}

use super::IdentitySnapshotRow as Snapshot;
