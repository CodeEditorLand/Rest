//! # Test::FactSnapshot::SidePassCache::Support::Cache::MarkerPath: marker path under the cache manager root
//!
//! ## Contract
//!
//! - `Fn(Manager, Kind, Input) -> PathBuf`: the marker path from the cache key
//!   relative path under the manager root.

/// The marker path from the cache key relative path under the manager root.
pub(crate) fn Fn(
	Manager: &Hosted::Cache::Manager::Manager,

	Kind: SidePassCache::Kind,

	Input: &str,
) -> PathBuf {
	Manager.Root().join(Cache_Key(Kind, Input).Relative_Path())
}

use std::path::PathBuf;

use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::Cache::CacheKey::Fn as Cache_Key;
