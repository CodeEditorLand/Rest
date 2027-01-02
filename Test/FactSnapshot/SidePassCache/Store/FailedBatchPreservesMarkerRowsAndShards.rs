//! # Test::FactSnapshot::SidePassCache::Store::FailedBatchPreservesMarkerRowsAndShards: failed side-pass batch rollback and marker preservation
//!
//! ## Contract
//!
//! - `Fn`: a failed batched side-pass publish rolls back rows/shards and
//!   leaves the prior marker valid; a committed batch requires a fresh
//!   `Record` to hit.

/// A failed batched side-pass publish rolls back and leaves the prior marker valid.
#[test]
pub fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "atomic");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,
		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input = Kind.Input_Digest(&Root);

	let Rows0 = vec![Lifecycle_Row("Starting", 1)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows0).expect("write rows");

	Store::Shard::Seal::All::Fn(&Store).expect("seal baseline");

	let Digest0 =
		Store::Foundation::Family::Table_Digest::Fn(&Store, "LifecyclePhase")
			.expect("table digest");

	let Shards0: Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| {
			Store::Shard::Digest::Fn(&Store, Each).expect("shard digest")
		})
		.collect();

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

	let Rows1 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 2)];

	let Shard = Shard::Upstream;

	let Shards = [Shard];

	let mut Passes = vec![
		SidePass::Pass::New("lifecyclePhase", || {
			Store::Shard::Publish::Fn(&Store, Shard, || {
				Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
			})
		}),
		SidePass::Pass::New("failing", || {
			Err::<usize, String>(String::from("injected failure"))
		}),
	];

	let Outcome = SidePass::Publish(&Store, &Shards, &mut Passes);

	assert!(!Outcome.Committed);

	assert!(
		Outcome
			.Results
			.iter()
			.any(|(Name, Result)| { *Name == "failing" && Result.is_err() })
	);

	assert_eq!(
		Store::Upstream::LifecyclePhase::Read(&Store).expect("read rows"),
		Rows0
	);

	assert_eq!(
		Store::Foundation::Family::Table_Digest::Fn(&Store, "LifecyclePhase")
			.expect("table digest"),
		Digest0
	);

	let Shards1: Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| {
			Store::Shard::Digest::Fn(&Store, Each).expect("shard digest")
		})
		.collect();

	assert_eq!(Shards1, Shards0);

	assert!(Store::Shard::Verify::Fn(&Store).expect("verify").is_empty());

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit(),
			"failed batch leaves the prior marker valid"
		);
	}

	// A changed input still reports Input_Changed after the failed batch: no
	// stale marker was pruned or re-recorded by the rolled-back publish.
	std::fs::write(
		&Input_File,
		b"export enum LifecyclePhase { Starting = 1, Ready = 2 }\n",
	)
	.expect("change input");

	let Changed_Input = Kind.Input_Digest(&Root);

	assert_ne!(Changed_Input, Input);

	{
		let Snap = Snapshot_Of(&Store);

		let Miss = SidePassCache::Probe(
			&Manager,
			&Root,
			Kind,
			&Changed_Input,
			Some(&Snap),
		);

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Input_Changed);
	}

	std::fs::write(
		&Input_File,
		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("restore input");

	assert_eq!(Kind.Input_Digest(&Root), Input);

	let mut Passes = vec![SidePass::Pass::New("lifecyclePhase", || {
		Store::Shard::Publish::Fn(&Store, Shard, || {
			Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		})
	})];

	let Outcome = SidePass::Publish(&Store, &Shards, &mut Passes);

	assert!(Outcome.Committed, "batch commits: {:?}", Outcome.Error);

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),
			Why_Rebuilt::Output_Changed
		);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input,
			Some(&Snap),
			None
		));

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	assert!(Store::Shard::Verify::Fn(&Store).expect("verify").is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Stage::Why_Rebuilt;
use LibraryRest::CLI::Run::Inspect::Fact::{SidePass, SidePassCache};
use Store::Shard::Enum::StoreShardEnum as Shard;

use crate::SidePassCache::Support::{
	Cache::Manager::Fn as Manager,
	Cache::SnapshotOf::Fn as Snapshot_Of,
	Input::LifecycleInput::Fn as Lifecycle_Input,
	Row::LifecycleRow::Fn as Lifecycle_Row,
};
