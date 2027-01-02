//! # Test::FactSnapshot::SidePassCache::Metrics::SummaryAndHostedCacheCounters: summary line, held counters and Hosted cache metrics
//!
//! ## Contract
//!
//! - `Fn`: `Summary::Line`, the process-local `Counters` holder and
//!   `Hosted::Cache::Metrics::Shared` hit/miss/write/pruned counters reflect
//!   probe/record/prune decisions.

/// Summary lines, process-local counters and Hosted cache counters reflect
/// probe, record and prune.
#[test]
pub fn Fn() {
	let Summary = SidePassCache::Summary {
		Hits: 3,

		Misses: 2,

		Derived: 4,

		Published: 1,

		Pruned: 5,
	};

	assert_eq!(
		Summary.Line(),
		"hits=3 misses=2 derived=4 published=1 pruned=5"
	);

	let Counters = SidePassCache::Counters::default();

	assert_eq!(Counters.Snapshot(), None);

	Counters.Record(&Summary);

	assert_eq!(Counters.Snapshot(), Some(Summary));

	Counters.Clear();

	assert_eq!(Counters.Snapshot(), None);

	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "metrics");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,
		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input = Kind.Input_Digest(&Root);

	Store::Upstream::LifecyclePhase::Write(
		&Store,
		&[Lifecycle_Row("Starting", 1)],
	)
	.expect("write rows");

	let Before = Hosted::Cache::Metrics::Shared().Snapshot();

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			!SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input,
			Some(&Snap),
			None
		));
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let Removed = Hosted::Cache::Key::Key::Of(
		SidePassCache::Namespace,
		"removedKind",
		"producer",
		"source",
	)
	.expect("removed key");

	Manager
		.Write(&Removed, &serde_json::json!({"bogus":true}))
		.expect("write removed kind entry");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, Input.clone()),
			Some(&Snap),
		)
	};

	assert!(Report.Pruned >= 1);

	let After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After.Hits >= Before.Hits + 1);

	assert!(After.Misses >= Before.Misses + 1);

	assert!(After.Writes >= Before.Writes + 1);

	assert!(After.Pruned >= Before.Pruned + Report.Pruned);

	// A corrupt marker read is observed by the shared Stage::Cache producer.
	Manager
		.Write(&Cache_Key(Kind, &Input), &serde_json::json!({"corrupt":true}))
		.expect("write corrupt marker for metrics");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			!SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let Corrupt_After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(
		Corrupt_After.Corrupt >= Before.Corrupt + 1,
		"corrupt marker read recorded by Hosted::Stage::Cache metrics"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::{
	Cache::{
		CacheKey::Fn as Cache_Key,
		PruneManager::Fn as Prune_Manager,
		SnapshotOf::Fn as Snapshot_Of,
	},
	Input::{
		InputsWith::Fn as Inputs_With,
		LifecycleInput::Fn as Lifecycle_Input,
	},
	Row::LifecycleRow::Fn as Lifecycle_Row,
};
