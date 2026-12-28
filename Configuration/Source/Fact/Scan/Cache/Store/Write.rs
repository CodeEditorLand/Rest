//! # Fact::Scan::Cache::Store::Write: atomic immutable record write
//!
//! ## Contract
//!
//! - `Fn(<Config>, <Record>) -> Result<bool, String>`: delegates to
//!   `Hosted::FactScan::Store::Write::Fn` — refuses a record whose `Schema` is
//!   not `Cache::Schema`; encodes the record once; returns `Ok(false)` when the
//!   record path already holds exactly these bytes; otherwise writes them to a
//!   unique temporary sibling (`<Key>.<pid>.<n>.tmp`) and renames it onto the
//!   record path, returning `Ok(true)`.
//! - `MUST` replace an existing record only when its bytes differ (a corrupt or
//!   truncated record under the same key is healed); a concurrent writer that
//!   stored the identical bytes turns the race into `Ok(false)`.
//! - `MUST` remove its temporary file on every failure; `MUST NOT` leave a
//!   partially written `<Key>.json` visible.
//!
//! ## Limits
//!
//! - No fsync: a crash may lose a record, which only costs a recomputation.
//! - A failed write is reported to the caller, which counts it and keeps the
//!   computed value.
//! - On Windows a differing existing record is removed before the retried
//!   rename; a reader in that window sees a miss, never a partial record.

/// Write one record atomically, healing a differing record under the same key.
pub fn Fn(
	Config:&Hosted::FactScan::Configuration::Struct,

	Record:&super::super::Record::Struct,
) -> Result<bool, String> {

	Hosted::FactScan::Store::Write::Fn(Config, Record)
}
