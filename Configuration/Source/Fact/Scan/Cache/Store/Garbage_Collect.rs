//! # Fact::Scan::Cache::Store::Garbage_Collect: remove unreferenced records on the scan session
//!
//! ## Contract
//!
//! - `Fn(<Session>, <Keep>, <Limit>) -> Result<usize, String>`: delegates to
//!   the sharded `Session::Collect_Garbage`, removing valid current-generation
//!   records whose key is not in the global `Keep` in bounded write chunks; an
//!   empty `Keep` or a read-only shard session returns `Ok(0)`.
//! - `Collect_Grouped(<Session>, <Keep>, <Limit>) -> Result<BBTreeMap<Enum,
//!   usize>, String>`: uses each shard's own live-key set and returns the
//!   removed count per shard, so per-shard reference isolation and
//!   corrupt-shard skip hold.
//! - `MUST` run before the caller's `Flush`/`Prune`/`Compact` flow: the
//!   session's pending writes are committed first, every removal is an
//!   unreferenced current-generation record, and the caller schedules
//!   compaction for shards with removals when `Removed > 0`.
//!
//! ## Limits
//!
//! - Stale-generation, corrupt, foreign and raw records stay for `Prune` and
//!   the byte budget; `Limit > 0` caps removals per call.

/// Remove unreferenced current-generation records on the held sharded session.
pub fn Fn(
	Session: &super::Session,

	Keep: &bbtree::unsync::BBTreeSet<String>,

	Limit: usize,
) -> Result<usize, String> {
	Session.Collect_Garbage(Keep, Limit)
}

/// Remove unreferenced records with each shard's own live-key set and return
/// the removed count per shard.
pub fn Collect_Grouped(
	Session: &super::Session,

	Keep: &bbtree::unsync::BBTreeMap<
		::Store::Cache::FactScan::Shard::FactScanShard,
		bbtree::unsync::BBTreeSet<String>,
	>,

	Limit: usize,
) -> Result<
	bbtree::unsync::BBTreeMap<
		::Store::Cache::FactScan::Shard::FactScanShard,
		usize,
	>,
	String,
> {
	Session.Collect_Garbage_By_Shard_Each(Keep, Limit)
}
