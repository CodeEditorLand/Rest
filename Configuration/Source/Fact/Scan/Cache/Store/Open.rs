//! # Fact::Scan::Cache::Store::Open: open the scan's sharded cache session
//!
//! ## Contract
//!
//! - `Fn(<Config>) -> Result<Option<Session>, String>`: returns `Ok(None)` and
//!   creates nothing when the cache is disabled or the configured directory is
//!   empty; otherwise opens the sharded typed redb cache through
//!   `Store::Cache::FactScan::Shard::Session::Open_Advisory`: adopts a legacy
//!   `<Directory>/records.redb` database into its source-group shards, then
//!   opens each shard's strict writer when available, else that shard's
//!   read-only advisory session when another writer holds it.
//! - A failed open with no usable shard is returned to the caller, which counts
//!   it as a cache error and continues uncached; per-shard read-only advisory
//!   fallback is reported through `Session::Is_Writable` (false only when no
//!   shard is writable) and the caller counts the writer fallback once while
//!   still reusing warm records; the cache never fails the scan.
//!
//! ## Limits
//!
//! - One sharded session per scan; parallel workers share the held per-shard
//!   writer handles instead of reopening a database.

/// Open the scan's sharded cache session, or `None` when the cache is off.
pub fn Fn(
	Config:&Hosted::FactScan::Configuration::Struct,
) -> Result<Option<super::Session>, String> {
	if !Config.Enabled || Config.Directory.as_os_str().is_empty() {
		return Ok(None);
	}

	::Store::Cache::FactScan::Shard::Session::Open_Advisory(Config).map(Some)
}