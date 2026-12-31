//! # Identity::SymbolID: a symbol handle, valid only within one snapshot

/// A symbol handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct IdentitySymbolID(pub u32);
