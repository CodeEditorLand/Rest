//! # Identity::Snapshot::Module: the handle for a module identity

impl Snapshot {

	/// The handle for a module identity.
	pub fn Module(&mut self, Name:&str) -> ModuleID {
		ModuleID(self.Module.ID(Name))
	}
}

use super::Struct as Snapshot;

use crate::Identity::ModuleID::Struct as ModuleID;
