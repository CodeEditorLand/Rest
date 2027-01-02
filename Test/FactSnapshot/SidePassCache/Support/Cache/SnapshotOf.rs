//! # Test::FactSnapshot::SidePassCache::Support::Cache::SnapshotOf: store family snapshot helper
//!
//! ## Contract
//!
//! - `Fn(Store) -> Snapshot`: the store family snapshot at `Store`, panicking
//!   with `store snapshot` when unavailable.

/// The store family snapshot at `Store`.
pub(crate) fn Fn(Store: &Path) -> Snapshot {
	Store::Foundation::Family::Snapshot::Fn(Store).expect("store snapshot")
}

use std::path::Path;

use Store::Foundation::Family::Snapshot::FamilySnapshotType as Snapshot;
