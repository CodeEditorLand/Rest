//! # Fact::Scan::Cache::Store::Open: open the scan's cache session
//!
//! ## Contract
//!
//! - `Fn(<Config>) -> Result<Option<Session>, String>`: returns `Ok(None)` and
//!   creates nothing when the cache is disabled or the configured directory is
//!   empty; otherwise opens the typed redb cache database through
//!   `Store::Cache::FactScan::Session::Open_Advisory`: the strict writer when
//!   available, else a read-only advisory session over the existing database
//!   when another writer holds it.
//! - A failed open with no usable database is returned to the caller, which
//!   counts it as a cache error and continues uncached; a read-only advisory
//!   session is reported through `Session::Is_Writable` and the caller counts
//!   the writer fallback once while still reusing warm records; the cache
//!   never fails the scan.
//!
//! ## Limits
//!
//! - One session per scan; parallel workers share the held writer handle
//!   instead of reopening the database.

/// Open the scan's cache session, or `None` when the cache is off.
pub fn Fn(
	Config:&Hosted::FactScan::Configuration::Struct,
) -> Result<Option<super::Session>, String> {
	if !Config.Enabled || Config.Directory.as_os_str().is_empty() {
		return Ok(None);
	}

	::Store::Cache::FactScan::Session::Open_Advisory(Config).map(Some)
}
