//! # Identity::Snapshot::Resource: the handle for a resource identity

impl Snapshot {

	/// The handle for a resource identity.
	pub fn Resource(&mut self, Name:&str) -> ResourceID {
		ResourceID(self.Resource.ID(Name))
	}
}

use super::IdentitySnapshotRow as Snapshot;

use crate::Identity::ResourceID::IdentityResourceID as ResourceID;
