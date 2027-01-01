//! # Fact::Scan::Cache: the Rest facade over `Hosted::FactScan`
//!
//! ## Contract
//!
//! - `Schema`: record schema tag (`land.fact-cache/1`), owned by
//!   `Hosted::FactScan::Schema`; a record with any other tag is a miss.
//! - `Collector_Version`: bump when any per-file collector, the symbol pre-pass
//!   or the OXC parse facade changes what a file contributes. Every key and
//!   record carries `Version::Fn()`: the shared schema tag, this collector
//!   version and the payload codec version (`Record::Codec::Version`), so a
//!   semantic bump invalidates every old record while a rebuilt `Rest` binary
//!   with unchanged semantics keeps warm records valid. The bounded prune
//!   evicts stale-generation records (any envelope whose `Version` differs from
//!   the configuration `Version`) before its byte budget, reclaiming their
//!   space.
//! - `Config::From_Env`: reads `LAND_FACT_CACHE` (on by default; `0`, `false`,
//!   `off`, `no` or `disabled` disables), `LAND_FACT_CACHE_DIR`,
//!   `LAND_FACT_CACHE_MAX_BYTES` and `LAND_FACT_SCAN_THREADS`.
//! - Records are advisory: a missing, corrupt or stale record is a miss; the
//!   cache never fails the scan and never writes the committed fact tree.
//! - Per-file index: alongside the content-addressed contribution and symbol
//!   records the same cache database holds one path-keyed index record per file
//!   (`Cache::Index::Entry`: trusted metadata `Stamp` - size, mtime, change/
//!   ctime, creation, file id, volume, attributes, trust - needs-symbols flag
//!   and coverage summary; the content SHA-256 is the envelope field and the
//!   parsed fact rows are the content-addressed contribution record that hash
//!   addresses) plus one compact manifest record listing the indexed paths. A
//!   scan stamps each candidate first: when the candidate's trusted stamp
//!   equals the stored trusted stamp field for field and the contribution and
//!   symbol records for its content hash are valid, the file text is neither
//!   read, hashed nor parsed. A stamp mismatch or an untrusted stamp reads and
//!   hashes the file; an
//!   unchanged hash reuses the content-addressed records and refreshes only the
//!   index entry, a changed hash re-collects that file and updates its index
//!   entry. Paths that left the walk are dropped from the manifest and their
//!   index records are removed through the held session; a removed path's
//!   content hash that reappears at a new path is counted as a detected rename
//!   (the new path's path-bearing rows are re-collected under the new path). A
//!   corrupt, foreign or missing index or manifest record is a miss that falls
//!   back to the content-addressed records and heals the index.
//! - Garbage collection: when pruning is enabled (`Max_Bytes > 0`) a scan
//!   builds the live-key reference from its indexed files (manifest key, index
//!   keys, contribution keys for the current kinds/enums digests and needed
//!   symbol keys) and removes valid current-generation records outside that
//!   reference in bounded chunks (`Cache::Garbage_Collect`), reclaiming old
//!   content hashes, kinds/enum generations and removed/renamed path records
//!   before the existing stale-generation and byte-budget prune. A candidate
//!   read failure skips GC for that scan; a missing/corrupt manifest or index
//!   in standalone GC skips that database; stale-generation, corrupt, foreign
//!   and raw records stay with `Prune` and the byte budget; compaction is
//!   scheduled through the shared Store compaction scheduler after removals.
//! - Sharded cache: records live in per-source-group databases
//!   (`<Directory>/<shard>/records.redb`; `Store::Cache::FactScan::Shard`), with
//!   the manifest in the `Other` shard and each file's index/contribution/symbol
//!   records in the shard selected by `Shard::Of::Relative`. A legacy
//!   `<Directory>/records.redb` is adopted by `Cache::Migration::Migrate`
//!   (Store copy with rollback of newly created shards on failure, then
//!   per-shard index and manifest verification/repair from valid legacy
//!   expectations); `Cache::Migration::Verify` repairs corrupt current-version
//!   index records and rebuilds the manifest from valid shard index records.
//!   Prune/GC use proportional per-shard budgets and per-shard compaction
//!   reports (`Cache::Store::Report`).
//! - Contribution and symbol records are keyed by the file's content SHA-256,
//!   its walk-relative path, the collector version, and (for a contribution)
//!   the digest of the declared fact kinds and of the merged cross-file
//!   enum/const table; the per-file index record is keyed by path and the
//!   manifest by version. Records are stored as typed binary envelopes in the
//!   Store-owned sharded redb cache databases (`Store::Cache::FactScan::Shard`)
//!   and are immutable once written (a changed record replaces the old bytes).
//! - The cache database lives in the shared cache base
//!   (`Target/build-reactor/fact-cache/records.redb` of the main workspace),
//!   never in the committed tree, and is bounded by `LAND_FACT_CACHE_MAX_BYTES`
//!   (512 MiB default) with stale-generation eviction followed by oldest-first
//!   byte-budget pruning. It is advisory and separate from the durable
//!   `Knowledge.redb` store, so pruning or clearing it never touches committed
//!   facts.
//! - Pruning and clearing reclaim freed database pages: after the scan session
//!   is dropped the cache database is scheduled through the shared Store
//!   compaction owner whenever records were removed or the file exceeds twice
//!   the record-byte budget (legacy bloat; redb's power-of-two page rounding
//!   leaves a healthy compacted cache near 1.5x the budget). The scheduler
//!   compacts only when reclaimable bytes, free-page ratio and write
//!   amplification pass its policy, skips no-op compactions, keeps freed pages
//!   in-file for redb reuse below those thresholds and records the
//!   why-compacted verdict exposed by `Cache::Store::Report::Fn`, so the
//!   on-disk file shrinks with the retained rows while warm scans inside that
//!   envelope do not run a no-op compact.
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
//! - The index fast path trusts `Hosted::Derivation::Incremental::Stamp`
//!   (Unix ctime/inode/device; Windows change time/NTFS file index/volume/
//!   creation/attributes; other platforms untrusted). A content change that
//!   keeps every stamp field equal (or a writer able to forge every exposed
//!   metadata field) is not detected until a cached record is missing or
//!   corrupt and the file is read; an untrusted stamp never matches and the
//!   scan reads and hashes the file while still reusing content-addressed
//!   records when the hash matches. The manifest is advisory too: a
//!   corrupt or missing manifest only disables removal detection for that scan
//!   (the next scan rewrites it), and an orphaned index record is evicted by
//!   the bounded prune.
//! - A removed or renamed path's content-addressed contribution and symbol
//!   records are reclaimed by GC when pruning is enabled, else by the bounded
//!   prune; their keys carry the old relative path, so no other file can reuse
//!   them.
//! - The key trusts `Collector_Version` and `Record::Codec::Version`; a
//!   collector, codec or schema change without a bump is not detected.
//! - A record is a typed binary envelope (compact binary payload), not JSON.

pub mod Config;

pub mod Garbage_Collect;

pub mod Index;

pub mod Key;

pub mod Migration;

pub mod Record;

pub mod Store;

pub mod Version;

/// Record schema tag, owned by `Hosted::FactScan`.
pub const Schema:&str = Hosted::FactScan::Schema;

/// Version of the per-file extraction the records hold; bump on any change to
/// `Collect`, `Symbols`, the per-file index stamp match semantics or the
/// collectors' outputs. The payload codec version lives in
/// `Record::Codec::Version`; the semantic version `Version::Fn()` composes this
/// constant with the schema tag and codec version, never with the running
/// binary's size or modification time. Version `3` carries the trusted
/// `Hosted::Derivation::Incremental::Stamp` index entry (old size+mtime index
/// records miss and the bounded prune evicts the stale generation).
/// Version `4` skips empty-string exported constants in the Constants
/// collector (the `!Value.is_empty()` emission guard), so a cached
/// contribution from version `3` cannot carry an empty-Value `Constant` row.
pub const Collector_Version:&str = "4";
