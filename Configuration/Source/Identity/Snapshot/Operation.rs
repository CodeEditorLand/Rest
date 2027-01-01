//! # Identity::Snapshot::Operation: the handle for an operation identity

impl Snapshot {

	/// The handle for an operation identity.
	pub fn Operation(&mut self, Name:&str) -> OperationID {
		OperationID(self.Operation.ID(Name))
	}
}

use super::IdentitySnapshotRow as Snapshot;

use crate::Identity::OperationID::IdentityOperationID as OperationID;
