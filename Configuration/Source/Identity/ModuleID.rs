//! # Identity::ModuleID: a module handle, valid only within one snapshot

/// A module handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct IdentityModuleID(pub u32);
