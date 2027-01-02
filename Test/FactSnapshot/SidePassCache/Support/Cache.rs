//! # Test::FactSnapshot::SidePassCache::Support::Cache: side-pass cache manager, key, marker path and snapshot helpers
//!
//! ## Contract
//!
//! - `CacheKey`: the side-pass cache key over `SidePassCache::Namespace`,
//!   kind name, generator, semantic input and configuration digest.
//! - `Manager`: a persistent cache manager rooted at `Root/stage-cache`.
//! - `MarkerPath`: the marker path from the cache key relative path under the
//!   manager root.
//! - `PruneManager`: a persistent manager rooted at `Root/stage-cache` with
//!   zero temp grace.
//! - `SnapshotOf`: the store family snapshot at `Store`, panicking with
//!   `store snapshot` when unavailable.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Cache/CacheKey.rs"]
pub mod CacheKey;

#[path = "Cache/Manager.rs"]
pub mod Manager;

#[path = "Cache/MarkerPath.rs"]
pub mod MarkerPath;

#[path = "Cache/PruneManager.rs"]
pub mod PruneManager;

#[path = "Cache/SnapshotOf.rs"]
pub mod SnapshotOf;
