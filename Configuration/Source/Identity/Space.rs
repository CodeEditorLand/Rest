//! # Identity::Space: one name space mapping names to handles and back

/// An empty space.
pub mod New;

/// The handle for a name, minting one on first sight.
pub mod ID;

/// The name behind a handle.
pub mod Name;

/// How many names the space holds.
pub mod Len;

/// One name space: names in, handles out, names back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IdentitySpace {
	/// Names mapped to their handles.
	ByName: BBTreeMap<String, u32>,

	/// Handles in first-seen order, indexed by handle.
	ByID: Vec<String>,
}

use bbtree::unsync::BBTreeMap;
