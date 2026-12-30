//! # Fact::Scan::Cache: the Rest facade over `Hosted::FactScan`
//!
//! ## Contract
//!
//! - `Schema`: record schema tag (`land.fact-cache/1`), owned by
//!   `Hosted::FactScan::Schema`; a record with any other tag is a miss.
//! - `Collector_Version`: bump when any per-file collector, the symbol pre-pass
//!   or the OXC parse facade changes what a file contributes without rebuilding
//!   the binary. Every key and record carries `Version::Fn()`: this constant,
//!   the Rest package version and the running executable's size and
//!   modification time, so a rebuilt binary or a bump invalidates every old
//!   record; the bounded prune evicts stale-generation records (any envelope
//!   whose `Version` differs from the configuration `Version`) before its
//!   byte budget, reclaiming their space.
//! - `Config::From_Env`: reads `LAND_FACT_CACHE` (on by default; `0`, `false`,
//!   `off`, `no` or `disabled` disables), `LAND_FACT_CACHE_DIR`,
//!   `LAND_FACT_CACHE_MAX_BYTES` and `LAND_FACT_SCAN_THREADS`.
//! - Records are advisory: a missing, corrupt or stale record is a miss; the
//!   cache never fails the scan and never writes the committed fact tree.
//! - Every record is keyed by the file's content SHA-256, its walk-relative
//!   path, the collector version, and (for a contribution) the digest of the
//!   declared fact kinds and of the merged cross-file enum/const table. Records
//!   are stored as typed binary envelopes in the Store-owned redb cache
//!   database (`Store::Cache::FactScan`) and are immutable once written.
//! - The cache database lives in the shared cache base
//!   (`Target/build-reactor/fact-cache/records.redb` of the main workspace),
//!   never in the committed tree, and is bounded by `LAND_FACT_CACHE_MAX_BYTES`
//!   (512 MiB default) with stale-generation eviction followed by oldest-first
//!   byte-budget pruning. It is advisory and separate from the durable
//!   `Knowledge.redb` store, so pruning or clearing it never touches committed
//!   facts.
//! - Pruning and clearing reclaim freed database pages: after the scan session
//!   is dropped the cache database is compacted through the shared Store
//!   compaction owner whenever records were removed or the file exceeds twice
//!   the record-byte budget (legacy bloat; redb's power-of-two page rounding
//!   leaves a healthy compacted cache near 1.5x the budget), so the on-disk
//!   file shrinks with the retained rows while warm scans inside that envelope
//!   do not run a no-op compact.
//!
//! ## Limits
//!
//! - Enabled by default: a cold scan parses and collects every file and stores
//!   one record per file contribution and symbol pre-pass result; a warm scan
//!   reuses every unchanged record and parses only changed files. With
//!   `LAND_FACT_CACHE` naming a false value the scan reads and writes no cache
//!   and produces the uncached outcome (the symbol pre-pass still runs in
//!   parallel and merges in walk order, which is byte-identical).
//! - One held `Store::Cache::FactScan::Session` is the single writer of a scan:
//!   parallel workers share it, writes buffer in a bounded batch and commit
//!   together in one redb write transaction, and redb allows concurrent read
//!   transactions; a prune may race a reader and only turns that read into a
//!   miss. A concurrent scan whose writer open is refused falls back to a
//!   read-only advisory session over the same database: warm records are still
//!   reused, writes and prune are skipped, and the fallback is counted once.
//! - The key trusts `Collector_Version`; a collector change without a bump is
//!   not detected.
//! - A record is a typed binary envelope (compact binary payload), not JSON.

pub mod Config;

pub mod Key;

pub mod Record;

pub mod Store;

pub mod Version;

/// Record schema tag, owned by `Hosted::FactScan`.
pub const Schema:&str = Hosted::FactScan::Schema;

/// Version of the per-file extraction the records hold; bump on any change to
/// `Collect`, `Symbols` or the collectors' outputs.
pub const Collector_Version:&str = "2";
