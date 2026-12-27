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
//!   record without deleting it (the bounded prune reclaims the space).
//! - `Config::From_Env`: reads `LAND_FACT_CACHE` (off by default; `1`, `true`,
//!   `on`, `yes` or `enabled` enables), `LAND_FACT_CACHE_DIR`,
//!   `LAND_FACT_CACHE_MAX_BYTES` and `LAND_FACT_SCAN_THREADS`.
//! - Records are advisory: a missing, corrupt or stale record is a miss; the
//!   cache never fails the scan and never writes the committed fact tree.
//! - Every record is keyed by the file's content SHA-256, its walk-relative
//!   path, the collector version, and (for a contribution) the digest of the
//!   declared fact kinds and of the merged cross-file enum/const table. Records
//!   are immutable once written and appear only through a unique temporary
//!   sibling and a rename.
//! - The cache lives under the configured target (`Target/fact-cache`), never
//!   in the committed tree, and is bounded by `LAND_FACT_CACHE_MAX_BYTES` (512
//!   MiB default) with oldest-first pruning.
//!
//! ## Limits
//!
//! - Opt-in: with `LAND_FACT_CACHE` unset the scan reads and writes no cache
//!   and produces the uncached outcome (the symbol pre-pass still runs in
//!   parallel and merges in walk order, which is byte-identical).
//! - Record reads and writes are lock-free: records are content-addressed and
//!   written atomically, so concurrent writers store identical bytes; a prune
//!   may race a reader and only turns that read into a miss. The shared
//!   primitive's prune and clear take the cross-process cache lock.
//! - The key trusts `Collector_Version`; a collector change without a bump is
//!   not detected.
//! - A record is a JSON document (serde_json), not a compressed format.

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
