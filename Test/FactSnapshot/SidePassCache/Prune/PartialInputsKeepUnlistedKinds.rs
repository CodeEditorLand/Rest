//! # Test::FactSnapshot::SidePassCache::Prune::PartialInputsKeepUnlistedKinds: partial input prune preserves unlisted valid kinds
//!
//! ## Contract
//!
//! - `Fn`: prune with an empty or partial current-input set still evicts
//!   removed kinds but keeps valid-kind markers; supplying a stale input then
//!   evicts the marker.

/// Prune with partial current inputs evicts removed kinds but keeps valid-kind
/// markers.
#[test]
pub fn Fn() {
	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "partial-inputs");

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

	// Empty inputs still prune the removed kind but keep the valid marker.
	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(&Manager, &Root, &[], Some(&Snap))
	};

	assert_eq!(Report.Dead, 1, "only the removed kind is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	// A partial input set for another kind keeps the unlisted valid marker.
	let Partial =
		[(SidePassCache::Kind::RouteShell, String::from("route-input"))];

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(&Manager, &Root, &Partial, Some(&Snap))
	};

	assert_eq!(Report.Dead, 0, "unlisted valid kind is kept: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	// Supplying a stale current input evicts the marker as before.
	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, String::from("stale-input")),
			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale supplied input evicts marker: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			!SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::{
	Cache::{PruneManager::Fn as Prune_Manager, SnapshotOf::Fn as Snapshot_Of},
	Input::{
		InputsWith::Fn as Inputs_With,
		LifecycleInput::Fn as Lifecycle_Input,
	},
	Row::LifecycleRow::Fn as Lifecycle_Row,
};
