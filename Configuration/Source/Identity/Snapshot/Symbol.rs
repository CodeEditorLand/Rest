//! # Identity::Snapshot::Symbol: the handle for a symbol identity

impl Snapshot {

	/// The handle for a symbol identity.
	pub fn Symbol(&mut self, Name:&str) -> SymbolID {
		SymbolID(self.Symbol.ID(Name))
	}
}

use super::IdentitySnapshotRow as Snapshot;

use crate::Identity::SymbolID::IdentitySymbolID as SymbolID;
