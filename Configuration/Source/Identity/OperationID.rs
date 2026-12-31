//! # Identity::OperationID: an operation handle, valid only within one snapshot

/// An operation handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct IdentityOperationID(pub u32);
