//! # Fact::Scan::Cache::Store::Open: open the scan's cache session
//!
//! ## Contract
//!
//! - `Fn(<Config>) -> Result<Option<Session>, String>`: returns `Ok(None)` and
//!   creates nothing when the cache is disabled or the configured directory is
//!   empty; otherwise opens (creating when absent) the typed redb cache
//!   database through `Store::Cache::FactScan::Session::Open`.
//! - A failed open is returned to the caller, which counts it as a cache error
//!   and continues uncached; the cache never fails the scan.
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

	::Store::Cache::FactScan::Session::Open(Config).map(Some)
}
