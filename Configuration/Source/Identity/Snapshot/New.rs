//! # Identity::Snapshot::New: an empty snapshot

use super::Struct as Snapshot;

impl Snapshot {
	/// An empty snapshot.
	pub fn New() -> Snapshot { Snapshot::default() }
}
