//! # Identity::ResourceID: a resource handle, valid only within one snapshot

/// A resource handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct IdentityResourceID(pub u32);
