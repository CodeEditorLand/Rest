//! # Identity::Snapshot: the four name spaces one compilation uses

/// An empty snapshot.
pub mod New;

/// The handle for a module identity.
pub mod Module;

/// The handle for an operation identity.
pub mod Operation;

/// The handle for a resource identity.
pub mod Resource;

/// The handle for a symbol identity.
pub mod Symbol;

/// The four name spaces one compilation uses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IdentitySnapshotRow {
	/// Module identities.
	pub Module: Space,

	/// Operation identities.
	pub Operation: Space,

	/// Resource identities.
	pub Resource: Space,

	/// Symbol identities.
	pub Symbol: Space,
}

use super::Space::IdentitySpace as Space;
