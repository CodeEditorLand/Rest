//! # Test::FactSnapshot::SidePassCache::Prune::RespectsActiveLeaseAndEvictsAfterRelease: active slot lease prevents early eviction
//!
//! ## Contract
//!
//! - `Fn`: a stale-input marker under an active slot lease survives prune
//!   (Probe reports `Input_Changed`), and after lease release prune evicts it
//!   and `Record` heals it. touched.

/// An active slot lease keeps a stale marker until release, then prune evicts
/// it.
#[test]
pub fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "lease");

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

	let Input0 = Kind.Input_Digest(&Root);

	Store::Upstream::LifecyclePhase::Write(
		&Store,
		&[Lifecycle_Row("Starting", 1)],
	)
	.expect("write rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input0,
			Some(&Snap),
			None
		));
	}

	std::fs::write(
		&Input_File,
		b"export enum LifecyclePhase { Starting = 1, Ready = 2 }\n",
	)
	.expect("change input");

	let Input1 = Kind.Input_Digest(&Root);

	assert_ne!(Input1, Input0);

	let Lease = Manager
		.Lease(&Cache_Key(Kind, &Input0))
		.expect("acquire marker slot lease");

	// The stale-input marker is dead but leased, so prune cannot evict it.
	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, Input1.clone()),
			Some(&Snap),
		)
	};

	assert_eq!(
		Report.Dead, 0,
		"leased stale marker is not evicted: {Report:?}"
	);

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Input_Changed);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input0, Some(&Snap))
				.Is_Hit()
		);
	}

	drop(Lease);

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, Input1.clone()),
			Some(&Snap),
		)
	};

	assert!(
		Report.Dead >= 1,
		"stale marker evicted after lease release: {Report:?}"
	);

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Why(),
			Why_Rebuilt::Cold
		);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input1,
			Some(&Snap),
			None
		));

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Stage::Why_Rebuilt;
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
