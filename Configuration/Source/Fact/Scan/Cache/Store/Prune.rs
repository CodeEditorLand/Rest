//! # Fact::Scan::Cache::Store::Prune: keep the cache directory bounded
//!
//! ## Contract
//!
//! - `Fn(<Config>, <Clock>) -> Result<usize, String>`: delegates to
//!   `Store::Cache::FactScan::Prune`, which removes the oldest records
//!   (stored write timestamp, key as tie-break) from the typed redb cache
//!   database until the total record bytes fit `Max_Bytes`; returns the
//!   number of records removed. `Max_Bytes == 0` removes nothing and a missing
//!   cache database is `Ok(0)` and creates nothing.
//! - `MUST` run in one redb write transaction on the shared single-writer
//!   handle; a concurrent writer is waited for through the shared bounded lock
//!   retry.
//!
//! ## Limits
//!
//! - The stored write timestamp is the only age signal; a copied cache keeps
//!   its timestamps and may evict a still-useful record, which only costs one
//!   recomputation.
//! - `Max_Bytes == 0` disables the budget.
//! - Record reads and writes are lock-free: a concurrent reader may miss a
//!   record this prune removes.

/// Prune the cache directory to its byte budget.
pub fn Fn(
	Config:&Hosted::FactScan::Configuration::Struct,

	Clock:&dyn Hosted::Time::Clock,
) -> Result<usize, String> {
	::Store::Cache::FactScan::Prune::Fn(Config, Clock)
}
