//! # Fact::Scan::Cache::Store: thin Rest facades over `Store::Cache::FactScan`
//!
//! ## Contract
//!
//! - `Session`: the one held writer handle of a scan
//!   (`Store::Cache::FactScan::Session::Struct`); parallel workers share it.
//! - `Open::Fn(<Config>) -> Result<Option<Session>, String>`: opens the typed
//!   redb cache database below `<Config.Directory>/records.redb` when the
//!   cache is enabled and the directory is non-empty; disabled or empty is
//!   `Ok(None)` and creates nothing.
//! - `Read::Fn(<Session>, <Key>) -> Option<Record::Struct>`: reads and decodes
//!   one record; a missing, corrupt, foreign or undecodable record is `None`.
//! - `Write::Fn(<Session>, <Record>) -> Result<bool, String>`: encodes the
//!   record into the typed binary envelope and writes it atomically in one
//!   redb write transaction; `Ok(true)` when this call created or healed the
//!   record, `Ok(false)` when the exact record bytes already existed.
//! - `Prune::Fn(<Config>, <Clock>) -> Result<usize, String>`: bounded oldest-
//!   first GC over the cache database; removes records until the total record
//!   bytes fit `Max_Bytes`; returns the number of records removed.
//! - `Clear`: re-exported `Store::Cache::FactScan::Clear`.
//!
//! ## Limits
//!
//! - Record reads use redb read transactions and writes are serialized by the
//!   single-writer handle; a failed read is a miss and a failed write is
//!   reported to the caller, which counts it as a cache error.
//! - No JSON files and no second cache: the retired `Target/fact-cache/records`
//!   JSON tree is replaced by the typed Store-owned redb database.

pub mod Open;

pub mod Prune;

pub mod Read;

pub mod Write;

/// The one held writer handle of a scan's cache database.
pub type Session = ::Store::Cache::FactScan::Session::Struct;

pub use ::Store::Cache::FactScan::Clear;
