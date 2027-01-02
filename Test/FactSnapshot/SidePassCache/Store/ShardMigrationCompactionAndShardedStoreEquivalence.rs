//! # Test::FactSnapshot::SidePassCache::Store::ShardMigrationCompactionAndShardedStoreEquivalence: sharded and direct store equivalence across migration and compaction
//!
//! ## Contract
//!
//! - `Fn`: a shard-published/sealed store equals the direct store (rows,
//!   shard digests, `Shard::Verify`); `Shard::Migrate` and `Derived::Compact`
//!   preserve the side-pass hit, while a sharded row change invalidates and
//!   is pruned.

/// A sharded store equals the direct store and preserves the side-pass hit across migration and compaction.
#[test]
pub fn Fn() {
	let Dir = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "shards");

	let Direct_Root = Dir.join("direct");

	let Sharded_Root = Dir.join("sharded");

	std::fs::create_dir_all(&Direct_Root).expect("direct root");

	std::fs::create_dir_all(&Sharded_Root).expect("sharded root");

	for Root in [&Direct_Root, &Sharded_Root] {
		let Input_File = Lifecycle_Input(Root);

		std::fs::create_dir_all(Input_File.parent().expect("input parent"))
			.expect("create input directory");

		std::fs::write(
			&Input_File,
			b"export enum LifecyclePhase { Starting = 1 }\n",
		)
		.expect("write input");
	}

	let Direct = Direct_Root.join("Knowledge.redb");

	let Sharded = Sharded_Root.join("Knowledge.redb");

	let Rows0 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 2)];

	Store::Upstream::LifecyclePhase::Write(&Direct, &Rows0)
		.expect("direct rows");

	let Shard = Shard::Upstream;

	Store::Shard::Publish::Group::Fn(&Sharded, &[Shard], || {
		Store::Upstream::LifecyclePhase::Write(&Sharded, &Rows0)
	})
	.expect("sharded rows");

	Store::Shard::Seal::All::Fn(&Direct).expect("seal direct");

	Store::Shard::Seal::All::Fn(&Sharded).expect("seal sharded");

	for Each in Store::Shard::All::Fn() {
		assert_eq!(
			Store::Shard::Digest::Fn(&Direct, Each).expect("direct digest"),
			Store::Shard::Digest::Fn(&Sharded, Each).expect("sharded digest")
		);
	}

	assert!(
		Store::Shard::Verify::Fn(&Direct).expect("verify direct").is_empty()
	);

	assert!(
		Store::Shard::Verify::Fn(&Sharded).expect("verify sharded").is_empty()
	);

	assert_eq!(
		Store::Upstream::LifecyclePhase::Read(&Direct).expect("read direct"),
		Store::Upstream::LifecyclePhase::Read(&Sharded).expect("read sharded")
	);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Direct_Input = Kind.Input_Digest(&Direct_Root);

	let Sharded_Input = Kind.Input_Digest(&Sharded_Root);

	let Direct_Manager = Manager(&Direct_Root);

	let Sharded_Manager = Manager(&Sharded_Root);

	{
		let Snap = Snapshot_Of(&Direct);

		assert!(SidePassCache::Record(
			&Direct_Manager,
			&Direct_Root,
			Kind,
			&Direct_Input,
			Some(&Snap),
			None
		));
	}

	{
		let Snap = Snapshot_Of(&Sharded);

		assert!(SidePassCache::Record(
			&Sharded_Manager,
			&Sharded_Root,
			Kind,
			&Sharded_Input,
			Some(&Snap),
			None
		));
	}

	let Direct_Outputs = {
		let Snap = Snapshot_Of(&Direct);

		let Decision = SidePassCache::Probe(
			&Direct_Manager,
			&Direct_Root,
			Kind,
			&Direct_Input,
			Some(&Snap),
		);

		assert!(Decision.Is_Hit());

		Decision.Outputs().to_vec()
	};

	let Sharded_Outputs = {
		let Snap = Snapshot_Of(&Sharded);

		let Decision = SidePassCache::Probe(
			&Sharded_Manager,
			&Sharded_Root,
			Kind,
			&Sharded_Input,
			Some(&Snap),
		);

		assert!(Decision.Is_Hit());

		Decision.Outputs().to_vec()
	};

	assert_eq!(
		Direct_Outputs, Sharded_Outputs,
		"sharded and direct stores record equal side-pass outputs"
	);

	let Report = {
		let Snap = Snapshot_Of(&Direct);

		SidePassCache::Prune(
			&Direct_Manager,
			&Direct_Root,
			&Inputs_With(&Direct_Root, Kind, Direct_Input.clone()),
			Some(&Snap),
		)
	};

	assert_eq!(Report.Dead, 0, "direct valid marker is kept by prune");

	assert_eq!(Store::Shard::Migrate::Fn(&Direct).expect("migrate"), 0);

	let _ = Store::Derived::Compact::Fn(&Direct).expect("compact");

	Store::Shard::Seal::All::Fn(&Direct).expect("reseal direct");

	assert!(
		Store::Shard::Verify::Fn(&Direct).expect("verify migrated").is_empty()
	);

	{
		let Snap = Snapshot_Of(&Direct);

		assert!(
			SidePassCache::Probe(
				&Direct_Manager,
				&Direct_Root,
				Kind,
				&Direct_Input,
				Some(&Snap)
			)
			.Is_Hit(),
			"shard migration/compaction preserves the side-pass hit"
		);
	}

	let Rows1 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 3)];

	Store::Shard::Publish::Fn(&Sharded, Shard, || {
		Store::Upstream::LifecyclePhase::Write(&Sharded, &Rows1)
	})
	.expect("sharded change");

	assert!(
		Store::Shard::Verify::Fn(&Sharded).expect("verify changed").is_empty()
	);

	{
		let Snap = Snapshot_Of(&Sharded);

		let Miss = SidePassCache::Probe(
			&Sharded_Manager,
			&Sharded_Root,
			Kind,
			&Sharded_Input,
			Some(&Snap),
		);

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Changed);
	}

	let Report = {
		let Snap = Snapshot_Of(&Sharded);

		SidePassCache::Prune(
			&Sharded_Manager,
			&Sharded_Root,
			&Inputs_With(&Sharded_Root, Kind, Sharded_Input.clone()),
			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "changed shard table evicts stale marker");

	{
		let Snap = Snapshot_Of(&Sharded);

		let Miss = SidePassCache::Probe(
			&Sharded_Manager,
			&Sharded_Root,
			Kind,
			&Sharded_Input,
			Some(&Snap),
		);

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Cold);
	}

	Store::Shard::Publish::Fn(&Sharded, Shard, || {
		Store::Upstream::LifecyclePhase::Write(&Sharded, &Rows0)
	})
	.expect("sharded restore");

	{
		let Snap = Snapshot_Of(&Sharded);

		assert!(SidePassCache::Record(
			&Sharded_Manager,
			&Sharded_Root,
			Kind,
			&Sharded_Input,
			Some(&Snap),
			None
		));

		assert!(
			SidePassCache::Probe(
				&Sharded_Manager,
				&Sharded_Root,
				Kind,
				&Sharded_Input,
				Some(&Snap)
			)
			.Is_Hit()
		);
	}

	assert!(
		Store::Shard::Verify::Fn(&Sharded).expect("verify restored").is_empty()
	);

	assert_eq!(
		Store::Shard::Digest::Fn(&Direct, Shard).expect("direct digest"),
		Store::Shard::Digest::Fn(&Sharded, Shard).expect("sharded digest")
	);

	let _ = std::fs::remove_dir_all(&Dir);
}

use Hosted::Stage::Why_Rebuilt;
use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;
use Store::Shard::Enum::StoreShardEnum as Shard;

use crate::SidePassCache::Support::{
	Cache::Manager::Fn as Manager,
	Cache::SnapshotOf::Fn as Snapshot_Of,
	Input::InputsWith::Fn as Inputs_With,
	Input::LifecycleInput::Fn as Lifecycle_Input,
	Row::LifecycleRow::Fn as Lifecycle_Row,
};
