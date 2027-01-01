//! # Fact::Scan::Cache::Store::Report: last scheduler verdict per shard database
//!
//! ## Contract
//!
//! - `Fn(<Config>, <Shard>) -> Option<Store::Derived::Compact::Outcome::ScanOutcomeRow>`:
//!   the last compaction scheduler outcome recorded for that shard database
//!   path, naming why the shard was or was not compacted; `None` when the cache
//!   is disabled, the directory is empty or the scheduler never evaluated the
//!   shard.
//! - `All(<Config>) -> Vec<(Enum, Outcome::ScanOutcomeRow)>`: every shard path that has
//!   a recorded verdict, in `Shard::All::Fn` order.
//!
//! ## Limits
//!
//! - Process-local observability only; the outcome is never persisted, so a
//!   fresh process reports no outcomes until the scheduler evaluates a shard
//!   database.

/// The last scheduler outcome for one shard database.
pub fn Fn(
	Config:&Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Shard: ::Store::Cache::FactScan::Shard::FactScanShard,
) -> Option<::Store::Derived::Compact::Outcome::CompactOutcomeRow> {

	if !Config.Enabled || Config.Directory.as_os_str().is_empty() {
		return None;
	}

	::Store::Cache::FactScan::Shard::Report::Fn(Config, Shard)
}

/// Every shard database that has a recorded scheduler verdict.
pub fn All(
	Config:&Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> Vec<(
	::Store::Cache::FactScan::Shard::FactScanShard,

	::Store::Derived::Compact::Outcome::CompactOutcomeRow,
)> {

	if !Config.Enabled || Config.Directory.as_os_str().is_empty() {
		return Vec::new();
	}

	::Store::Cache::FactScan::Shard::Report::All(Config)
}
