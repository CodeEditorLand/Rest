//! # Test::FactScanCache: parity, invalidation, determinism, corruption,
//! precedence and merge behavior of the per-file fact-scan cache path
//!
//! ## Contract
//!
//! - `ParityAndReuse`: a cold or warm cache-enabled scan produces the same
//!   tables as the cache-disabled scan, and the typed `Stats` report cache
//!   hits, parses, bytes and writes as expected.
//! - `Invalidation`: editing a file re-collects only that file; an enum-table
//!   change re-collects every contribution; a kinds change re-collects every
//!   contribution but not the symbol records; a collector version change
//!   invalidates every record and the bounded prune evicts the old generation;
//!   removing a file removes it from the walk; rewriting a file with identical
//!   content and a new modification time reuses every record.
//! - `Determinism`: one worker, four workers, cold, warm and disabled runs
//!   produce the same outcome snapshot byte for byte.
//! - `CorruptionAndPruning`: corrupt, swapped and abandoned cache files are
//!   misses (never trusted, never fatal), corrupt records are healed, the prune
//!   bounds the cache, and the post-scan compact trigger skips warm
//!   steady-state scans while still reclaiming legacy bloat.
//! - `SharedPrimitiveParity`: the shared `Hosted::FactScan` primitive keeps
//!   Rest's exact key material and record envelope bytes, and the cache version
//!   is the semantic schema/collector/codec composition (no executable stamp).
//! - `Precedence`: two-file enum/const table collisions keep the later file's
//!   value within each category, and the last-wins merge stream pins enum
//!   entries before const entries (const overriding a synthetic colliding key).
//! - `MergeReferences`: a two-part `Merge::Fn` unions reference sets, derives
//!   `Dependents` and `Consumers` after the union, and keeps the earliest
//!   walk-order mined sample.
//! - `BatchAndAdvisory`: a tiny record batch bound produces the baseline
//!   outcome cold and warm; a scan whose writer open is refused opens a
//!   read-only advisory session that reuses warm records, skips writes and
//!   prune, counts the writer fallback once and reports `Cache_Read_Only`.
//! - `IndexIncremental`: the per-file index fast path (unchanged files skip
//!   reading, hashing and parsing), changed/metadata-only updates, removals,
//!   renames, corrupt/swapped index and corrupt manifest misses with healing,
//!   bounded parallel workers and snapshot equivalence with the full scan.
//! - `IndexGarbageCollect`: with pruning enabled, GC removes unreferenced
//!   current-generation contribution/symbol records after edits, removals and
//!   renames while keeping live records, tolerates corrupt manifest/index
//!   records, supports partial/resumable GC with `Limit` and equivalence,
//!   skips GC when `Max_Bytes == 0`, and leaves stale-generation eviction to
//!   `Prune` with separate counters.
//! - `IndexTrust`: trusted `Hosted::Derivation::Incremental::Stamp` hardening:
//!   a same-size content rewrite with restored mtime misses via change time/
//!   file identity and re-collects (old size+mtime would have hit), untrusted
//!   stored stamps fall back to read+hash+heal, and a metadata-only touch
//!   refreshes the index without reparsing.
//! - `IndexShardGarbageCollect`: `Reference::Grouped` partitions live keys by
//!   source group; standalone per-shard GC removes only each shard's orphan,
//!   retains live records, matches one combined database's surviving key set,
//!   and a corrupt shard manifest skips only that shard while another shard's
//!   GC still runs.
//! - `ShardMigration`: sharded cold/warm equivalence, legacy adoption without
//!   recomputation (including partial/interrupted shard state), legacy corrupt
//!   manifest/index repair during migration, `Cache::Migration::Verify` repair
//!   plus scan healing, and per-shard GC/prune budgets/reports.
//!
//! ## Limits
//!
//! - Opt-in: the target is declared with `required-features =
//!   ["FactScanCacheTest"]`, so a default `cargo test -p Rest` neither compiles
//!   nor runs it; invoke `cargo test -p Rest --features FactScanCacheTest
//!   --test FactScanCache`.
//! - Scratch trees live under the OS temp directory; no test touches the pinned
//!   Editor tree, the store or `Generated/Fact`.
//! - Timings in `Stats` are not asserted; only counters and snapshots are.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "FactScanCache/Support.rs"]
pub mod Support;

#[path = "FactScanCache/ParityAndReuse.rs"]
pub mod ParityAndReuse;

#[path = "FactScanCache/Invalidation.rs"]
pub mod Invalidation;

#[path = "FactScanCache/Determinism.rs"]
pub mod Determinism;

#[path = "FactScanCache/CorruptionAndPruning.rs"]
pub mod CorruptionAndPruning;

#[path = "FactScanCache/SharedPrimitiveParity.rs"]
pub mod SharedPrimitiveParity;

#[path = "FactScanCache/Precedence.rs"]
pub mod Precedence;

#[path = "FactScanCache/MergeReferences.rs"]
pub mod MergeReferences;

#[path = "FactScanCache/BatchAndAdvisory.rs"]
pub mod BatchAndAdvisory;

#[path = "FactScanCache/IndexIncremental.rs"]
pub mod IndexIncremental;

#[path = "FactScanCache/IndexGarbageCollect.rs"]
pub mod IndexGarbageCollect;

#[path = "FactScanCache/IndexTrust.rs"]
pub mod IndexTrust;

#[path = "FactScanCache/IndexShardGarbageCollect.rs"]
pub mod IndexShardGarbageCollect;

#[path = "FactScanCache/ShardMigration.rs"]
pub mod ShardMigration;
