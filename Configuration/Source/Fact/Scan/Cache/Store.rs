//! # Fact::Scan::Cache::Store: thin Rest facades over `Store::Cache::FactScan`
//!
//! ## Contract
//!
//! - `Session`: the one held writer handle of a scan
//!   (`Store::Cache::FactScan::Session::Struct`); parallel workers share it.
//! - `Open::Fn(<Config>) -> Result<Option<Session>, String>`: opens the typed
//!   redb cache database below `<Config.Directory>/records.redb` when the cache
//!   is enabled and the directory is non-empty (writer when available, else a
//!   read-only advisory session over the existing database); disabled or empty
//!   is `Ok(None)` and creates nothing.
//! - `Read::Fn(<Session>, <Key>) -> Option<Record::Struct>`: reads and decodes
//!   one record; a missing, corrupt, foreign or undecodable record is `None`.
//! - `Write::Fn(<Session>, <Record>) -> Result<bool, String>`: encodes the
//!   record into the typed binary envelope and buffers it in the session's
//!   bounded batch, committed together in one redb write transaction when the
//!   batch bound is reached or on `Session::Flush`; `Ok(true)` when this call
//!   created or healed the record, `Ok(false)` when the exact record bytes
//!   already existed or the session is a read-only advisory fallback.
//! - `Prune::Fn(<Config>, <Clock>) -> Result<usize, String>`: bounded GC over
//!   the cache database; commits buffered records, removes stale-generation
//!   records (envelope `Version` different from `Config.Version`), then
//!   removes the oldest remaining records until the total record bytes fit
//!   `Max_Bytes`; returns the number of records removed.
//! - `Compact::Fn(<Config>) -> Result<bool, String>`: reclaims freed pages in
//!   the existing cache database after the scan session is dropped, through the
//!   shared Store compaction owner; disabled, empty or absent is `Ok(false)` and
//!   creates nothing.
//! - `Clear`: re-exported `Store::Cache::FactScan::Clear`.
//!
//! ## Limits
//!
//! - Record reads use redb read transactions and writes are serialized by the
//!   single-writer handle and committed in bounded batches; a failed read is a
//!   miss and a failed commit is reported to the caller, which counts it as a
//!   cache error. A read-only advisory session reuses stored records and skips
//!   writes and prune.
//! - No JSON files and no second cache: the retired `Target/fact-cache/records`
//!   JSON tree is replaced by the typed Store-owned redb database.

pub mod Compact;

pub mod Open;

pub mod Prune;

pub mod Read;

pub mod Write;

/// The one held writer handle of a scan's cache database.
pub type Session = ::Store::Cache::FactScan::Session::Struct;

pub use ::Store::Cache::FactScan::Clear;
