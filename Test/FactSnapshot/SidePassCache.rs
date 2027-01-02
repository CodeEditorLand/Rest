//! # Test::FactSnapshot::SidePassCache: semantic per-derivation side-pass cache
//!
//! ## Contract
//!
//! - `Metrics`: `Summary::Line`, the process-local `Counters` holder and
//!   `Hosted::Cache::Metrics::Shared` counters reflect probe/record/prune
//!   decisions, and a whole-stage Fact cache hit records a fresh zero
//!   summary.
//! - `Probe`: per-derivation semantic input/output digests give cold, warm,
//!   input-change, input-removal, output-change/removal, store-removal and
//!   generated-file/object-removal decisions while leaving rows and digests
//!   unchanged on a hit; a marker with a foreign `Stage` or stale current-key
//!   payload misses, is pruned and heals through `Record`.
//! - `Prune`: bounded GC removes removed-kind, stale and corrupt markers,
//!   sweeps orphaned/replaced cached objects, preserves unrelated namespaces
//!   and leased markers, validates marker outputs and envelope identity,
//!   keeps unlisted kinds on partial inputs, and supports
//!   `Invalidate_Kind`/`Invalidate`.
//! - `Store`: a shard-published/sealed store equals the direct store; shard
//!   migration, compaction, seal and schema audit preserve the side-pass hit;
//!   a failed batched side-pass publish rolls back; sharded fact-cache
//!   migration/compaction leaves side-pass markers untouched.
//! - `Support`: shared side-pass cache fixtures, inputs and cache helpers.
//! - `MUST` use temporary directories only; no repository store or cache is
//!   touched.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.
//!
//! Schema index: declares the category modules `Metrics`, `Probe`, `Prune`,
//! `Store` and `Support`; each leaf owns one test or one shared support
//! fixture.

#[path = "SidePassCache/Metrics.rs"]
pub mod Metrics;

#[path = "SidePassCache/Probe.rs"]
pub mod Probe;

#[path = "SidePassCache/Prune.rs"]
pub mod Prune;

#[path = "SidePassCache/Store.rs"]
pub mod Store;

#[path = "SidePassCache/Support.rs"]
pub mod Support;
