//! # Fact::Scan::Cache::Store: thin Rest facades over `Store::Cache::FactScan` shards
//!
//! ## Contract
//!
//! - `Session`: the one held sharded session of a scan
//!   (`Store::Cache::FactScan::Shard::Session::Struct`) owning one existing
//!   single-writer session per upstream source-group shard; parallel workers
//!   share it.
//! - `Open::Fn(<Config>) -> Result<Option<Session>, String>`: adopts a legacy
//!   `<Config.Directory>/records.redb` database through the Store shard
//!   migration and opens `<Config.Directory>/<shard>/records.redb` per
//!   source-group shard when the cache is enabled and the directory is
//!   non-empty (per-shard writer when available, else that shard's read-only
//!   advisory session); disabled or empty is `Ok(None)` and creates nothing.
//! - `Read::Fn(<Session>, <Relative>, <Key>) ->
//!   Option<Record::CacheRecordRow>`: reads and decodes one record from the
//!   shard selected by `Relative`; a missing, corrupt, foreign or undecodable
//!   record is `None`.
//! - `Write::Fn(<Session>, <Record>) -> Result<bool, String>`: encodes the
//!   record into the typed binary envelope and buffers it in the
//!   `Record.Relative` shard's bounded batch, committed together in one redb
//!   write transaction when the batch bound is reached or on `Session::Flush`;
//!   `Ok(true)` when this call created or healed the record, `Ok(false)` when
//!   the exact record bytes already existed or the shard session is a read-only
//!   advisory fallback.
//! - `Prune::Fn(<Config>, <Clock>) -> Result<usize, String>`: bounded GC over
//!   every shard database; commits buffered records, removes stale-generation
//!   records (envelope `Version` different from `Config.Version`), then removes
//!   the oldest remaining records until each shard fits its proportional share
//!   of `Max_Bytes` (total retained bytes at most `Max_Bytes`); returns the
//!   number of records removed.
//! - `Compact::Fn(<Config>, <Removed>) -> Result<usize, String>`: schedules
//!   only shards with removals or a bloated shard cache after the scan session
//!   is dropped through the shared Store compaction scheduler
//!   (`Derived::Compact::Schedule::Fn` per shard path with label
//!   `fact-cache/<shard>`; reclaimable-bytes, free-page ratio and
//!   write-amplification thresholds with no-op suppression); returns how many
//!   shards made progress; disabled, empty or absent shards are skipped.
//! - `Report::Fn(<Config>, <Shard>) ->
//!   Option<Store::Derived::Compact::Outcome::ScanOutcomeRow>`: the last
//!   scheduler verdict for one shard database path (why it was or was not
//!   compacted); `All` returns every recorded shard verdict.
//! - `Remove::Fn(<Session>, <Relative>, <Key>) -> Result<bool, String>`:
//!   buffers a removal of one cache record in the `Relative` shard's bounded
//!   pending batch, returning `Ok(true)` when a buffered or stored record was
//!   removed and `Ok(false)` when the key was absent or the shard is read-only.
//! - `Garbage_Collect::Fn(<Session>, <Keep>, <Limit>) -> Result<usize,
//!   String>`: removes valid current-generation records whose key is not in
//!   `Keep` on the held sharded session; `Collect_Grouped` uses each shard's
//!   own keep set and returns the removed count per shard; `Limit > 0` caps
//!   removals per call, an empty `Keep` or read-only session is `Ok(0)`.
//! - `Clear`: re-exported `Store::Cache::FactScan::Shard::Clear` (clears every
//!   shard and compacts shards with removals).
//!
//! ## Limits
//!
//! - Record reads use redb read transactions and writes are serialized per
//!   shard by the single-writer handle and committed in bounded batches; a
//!   failed read is a miss and a failed commit is reported to the caller, which
//!   counts it as a cache error. A read-only advisory shard session reuses
//!   stored records and skips writes and prune.
//! - No JSON files and no second cache: each source-group shard is a typed
//!   Store-owned redb database under the one configured cache directory.

pub mod Compact;

pub mod Garbage_Collect;

pub mod Open;

pub mod Report;

pub mod Prune;

pub mod Read;

pub mod Remove;

pub mod Write;

/// The one held sharded session of a scan's cache databases.
pub type Session = ::Store::Cache::FactScan::Shard::Session::ShardSessionRow;

pub use ::Store::Cache::FactScan::Shard::Clear;
