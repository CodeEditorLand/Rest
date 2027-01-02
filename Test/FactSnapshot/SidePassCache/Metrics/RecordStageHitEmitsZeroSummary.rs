//! # Test::FactSnapshot::SidePassCache::Metrics::RecordStageHitEmitsZeroSummary: whole-stage hit zero summary
//!
//! ## Contract
//!
//! - `Fn`: a whole-stage Fact cache hit records a fresh zero summary instead
//!   of retaining a stale one.

/// A whole-stage Fact cache hit records a fresh zero summary.
#[test]
pub fn Fn() {
	let Holder = SidePassCache::Shared();

	Holder.Clear();

	Holder.Record(&SidePassCache::Summary {
		Hits: 2,
		Misses: 1,
		Derived: 1,
		Published: 1,
		Pruned: 3,
	});

	let Empty = SidePassCache::Record_Stage_Hit();

	assert_eq!(Empty, SidePassCache::Summary::default());

	assert_eq!(Empty.Line(), "hits=0 misses=0 derived=0 published=0 pruned=0");

	assert_eq!(Holder.Snapshot(), Some(SidePassCache::Summary::default()));

	Holder.Clear();

	assert_eq!(Holder.Snapshot(), None);
}

use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;
