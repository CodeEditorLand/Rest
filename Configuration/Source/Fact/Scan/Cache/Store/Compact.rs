//! # Fact::Scan::Cache::Store::Compact: reclaim freed pages in the cache database
//!
//! ## Contract
//!
//! - `Fn(<Config>) -> Result<bool, String>`: delegates to
//!   `Store::Cache::FactScan::Compact`, which compacts the existing cache
//!   database through the shared redb compaction owner and returns whether a
//!   compaction was performed; a disabled cache, an empty directory or an
//!   absent database is `Ok(false)` and creates nothing.
//!
//! ## Limits
//!
//! - The caller drops the scan's cache session before calling: redb refuses
//!   compaction while a transaction is open and the shared single-writer open
//!   refuses a second writer in the same process.

/// Compact the scan cache database, reclaiming freed pages.
pub fn Fn(
	Config:&Hosted::FactScan::Configuration::Struct,
) -> Result<bool, String> {
	if !Config.Enabled || Config.Directory.as_os_str().is_empty() {
		return Ok(false);
	}

	::Store::Cache::FactScan::Compact::Fn(Config)
}
