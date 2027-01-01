//! # Fact::Scan::Cache::Store::Compact: reclaim freed pages in shard cache databases
//!
//! ## Contract
//!
//! - `Fn(<Config>, <Removed>) -> Result<usize, String>`: delegates to
//!   `Store::Cache::FactScan::Shard::Compact`, which schedules only shards
//!   named in `Removed` (shards that removed records in this pass) or every
//!   existing shard when the total shard-cache size exceeds twice `Max_Bytes`
//!   (legacy bloat) through the shared redb compaction scheduler
//!   (`Derived::Compact::Schedule::Fn` per shard path with label
//!   `fact-cache/<shard>`), returning how many shards made progress; a disabled
//!   cache, an empty directory or an absent shard database is skipped and
//!   creates nothing. The scheduler skips no-op compactions and records the
//!   why-compacted verdict for `Report::Fn`/`Report::All`.
//! - `One(<Config>, <Shard>) -> Result<bool, String>`: schedules one shard
//!   database through the same shared scheduler.
//!
//! ## Limits
//!
//! - The caller drops the scan's cache session before calling: redb refuses
//!   compaction while a transaction is open and the shared single-writer open
//!   refuses a second writer in the same process.

/// Compact the shards with removals or a bloated shard cache.
pub fn Fn(
	Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Removed: &bbtree::unsync::BBTreeSet<
		::Store::Cache::FactScan::Shard::FactScanShard,
	>,
) -> Result<usize, String> {
	if !Config.Enabled || Config.Directory.as_os_str().is_empty() {
		return Ok(0);
	}

	::Store::Cache::FactScan::Shard::Compact::Fn(Config, Removed)
}

/// Compact one shard database, reclaiming freed pages.
pub fn One(
	Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Shard: ::Store::Cache::FactScan::Shard::FactScanShard,
) -> Result<bool, String> {
	if !Config.Enabled || Config.Directory.as_os_str().is_empty() {
		return Ok(false);
	}

	::Store::Cache::FactScan::Shard::Compact::One(Config, Shard)
}
