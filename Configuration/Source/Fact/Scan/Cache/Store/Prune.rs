//! # Fact::Scan::Cache::Store::Prune: keep the cache directory bounded
//!
//! ## Contract
//!
//! - `Fn(<Config>, <Clock>) -> Result<usize, String>`: delegates to
//!   `Hosted::FactScan::Store::Prune::Fn`, which walks `<Directory>/records`;
//!   removes `*.tmp` files older than one hour (abandoned interrupted writes);
//!   when `Max_Bytes > 0` and the `*.json` records exceed the budget, removes
//!   the oldest records (by modification time, path as tie-break) until the
//!   total fits; returns the number of files removed. It holds the shared cache
//!   lock `<Directory>/cache.lock` while pruning. File ages, lock wait and
//!   stale-lock age are measured against the injected `Hosted::Time::Clock`.
//! - `MUST` touch only `*.tmp` and `*.json` files below `<Directory>/records`
//!   plus its own lock file; a missing records directory is `Ok(0)`.
//! - `MUST` treat a failed removal as a skipped file, not an error.
//!
//! ## Limits
//!
//! - Modification time is the only age signal; a fresh checkout or copy that
//!   rewrites times may evict a still-useful record, which only costs one
//!   recomputation.
//! - `Max_Bytes == 0` disables the budget and only cleans abandoned
//!   temporaries.
//! - Record reads and writes are lock-free: a concurrent reader may miss a
//!   record this prune removes.

/// Prune the cache directory to its byte budget.
pub fn Fn(
	Config:&Hosted::FactScan::Configuration::Struct,

	Clock:&dyn Hosted::Time::Clock,
) -> Result<usize, String> {

	Hosted::FactScan::Store::Prune::Fn(Config, Clock)
}
