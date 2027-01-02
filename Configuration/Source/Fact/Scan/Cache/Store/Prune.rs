//! # Fact::Scan::Cache::Store::Prune: keep every shard cache database bounded
//!
//! ## Contract
//!
//! - `Fn(<Config>, <Clock>) -> Result<usize, String>`: delegates to
//!   `Store::Cache::FactScan::Shard::Prune`, which adopts a legacy database
//!   when present, commits buffered records and removes every record whose
//!   envelope `Version` differs from `Config.Version` (stale collector
//!   generations), then removes the oldest remaining records (stored write
//!   timestamp, key as tie-break) per shard until each shard fits its
//!   proportional share of `Max_Bytes` (total retained bytes at most
//!   `Max_Bytes`), then schedules compaction through `Compact::Fn` only for
//!   shards that removed records (the shared scheduler decides whether freed
//!   pages are reclaimed); a corrupt/locked shard is isolated and reported
//!   while the other shards still prune; returns the number of records removed.
//!   `Max_Bytes == 0` disables the prune and removes nothing; a missing cache
//!   database is `Ok(0)` and creates nothing.
//! - `MUST` commit buffered records first and run the removal in one redb write
//!   transaction per shard on the shared single-writer handle; a concurrent
//!   writer is waited for through the shared bounded lock retry.
//!
//! ## Limits
//!
//! - The stored write timestamp is the only age signal; a copied cache keeps
//!   its timestamps and may evict a still-useful record, which only costs one
//!   recomputation.
//! - `Max_Bytes == 0` disables the prune (budget and stale-generation eviction
//!   both remove nothing).
//! - A legacy `<Directory>/records.redb` database is first adopted and verified
//!   through `Cache::Migration::Migrate` (per-shard index/manifest repair) when
//!   present, then the sharded prune runs.
//! - Records whose header is not a well-formed envelope for the key (corrupt,
//!   foreign or raw bytes) carry no envelope version and are evicted only by
//!   the byte budget.
//! - Reads use redb read transactions; a concurrent prune may turn a read into
//!   a miss.

/// Prune every shard cache database to its proportional byte budget.
pub fn Fn(
	Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Clock: &dyn Hosted::Time::Clock::Clock,
) -> Result<usize, String> {
	if Config.Enabled
		&& !Config.Directory.as_os_str().is_empty()
		&& ::Store::Cache::FactScan::Path::Fn(Config).is_file()
	{
		super::super::Migration::Migrate(Config)?;
	}

	::Store::Cache::FactScan::Shard::Prune::Fn(Config, Clock)
}
