//! # Test::FactSnapshot::SidePassCache::Prune::EvictsRemovedStaleAndCorruptMarkers: bounded prune evicts removed, stale and corrupt markers
//!
//! ## Contract
//!
//! - `Fn`: bounded GC removes markers for removed kinds, stale
//!   inputs/outputs, stale owner/schema payloads, corrupt payloads and
//!   corrupt envelopes, keeps valid markers and unrelated stage-cache
//!   namespaces, and heals through `Record`.

/// Bounded prune evicts removed-kind, stale and corrupt markers while keeping valid ones.
#[test]
pub fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "prune");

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

	let Rows0 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 2)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows0).expect("write rows");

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

	let Foreign = Hosted::Cache::Key::Key::Of(
		"other-stage",
		"keep",
		"producer",
		"source",
	)
	.expect("foreign key");

	Manager
		.Write(&Foreign, &serde_json::json!({"keep":true}))
		.expect("write foreign entry");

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

		SidePassCache::Prune(&Manager, &Root, &All_Inputs(&Root), Some(&Snap))
	};

	assert!(Report.Dead >= 1, "removed kind is dead: {Report:?}");

	assert!(Manager.Entries().iter().all(|Entry| {
		!(Entry.Namespace == SidePassCache::Namespace
			&& Entry.Name == "removedKind")
	}));

	assert!(Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "other-stage" && Entry.Name == "keep"
	}));

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input0, Some(&Snap))
				.Is_Hit(),
			"valid marker survives prune"
		);
	}

	std::fs::write(
		&Input_File,
		b"export enum LifecyclePhase { Starting = 1, Ready = 3 }\n",
	)
	.expect("change input");

	let Input1 = Kind.Input_Digest(&Root);

	assert_ne!(Input1, Input0);

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, Input1.clone()),
			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale input marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(
			Miss.Why(),
			Why_Rebuilt::Cold,
			"pruned stale marker is gone"
		);
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input1,
			Some(&Snap),
			None
		));
	}

	let Rows1 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 3)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		.expect("write changed rows");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, Input1.clone()),
			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale output marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input1,
			Some(&Snap),
			None
		));
	}

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows0)
		.expect("write other rows");

	let Report = SidePassCache::Prune(
		&Manager,
		&Root,
		&Inputs_With(&Root, Kind, Input1.clone()),
		None,
	);

	assert_eq!(
		Report.Dead, 0,
		"a missing snapshot keeps input-current markers"
	);

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		.expect("restore rows");

	let Key = Cache_Key(Kind, &Input1);

	Manager
		.Write(&Key, &serde_json::json!({"corrupt":true}))
		.expect("write corrupt payload");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Cold);
	}

	// A fresh record heals a corrupt marker payload directly.
	{
		let Snap = Snapshot_Of(&Store);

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

	Manager
		.Write(&Key, &serde_json::json!({"corrupt":true}))
		.expect("rewrite corrupt payload");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, Input1.clone()),
			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "corrupt marker payload is dead: {Report:?}");

	let Stale = Hosted::Stage::Cache::Marker {
		Schema: String::from("land.stage-cache/0"),

		Stage: String::from("Rest.Fact.SidePass"),

		Generator: Kind.Generator(),

		Input_Digest: Input1.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: String::new(),

		Outputs: Vec::new(),
	};

	Manager.Write(&Key, &Stale).expect("write stale schema marker");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, Input1.clone()),
			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale owner/schema marker is dead: {Report:?}");

	std::fs::write(Marker_Path(&Manager, Kind, &Input1), b"not a cache entry")
		.expect("corrupt marker envelope");

	// A fresh record also overwrites and heals a corrupt marker envelope.
	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Cold);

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

	std::fs::write(Marker_Path(&Manager, Kind, &Input1), b"not a cache entry")
		.expect("rewrite corrupt marker envelope");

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
		Report.Corrupt_Removed >= 1,
		"corrupt envelope removed: {Report:?}"
	);

	assert!(!Marker_Path(&Manager, Kind, &Input1).is_file());

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input1,
			Some(&Snap),
			None
		));
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	assert!(Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "other-stage" && Entry.Name == "keep"
	}));

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Stage::Why_Rebuilt;
use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::{
	Cache::CacheKey::Fn as Cache_Key,
	Cache::MarkerPath::Fn as Marker_Path,
	Cache::PruneManager::Fn as Prune_Manager,
	Cache::SnapshotOf::Fn as Snapshot_Of,
	Input::AllInputs::Fn as All_Inputs,
	Input::InputsWith::Fn as Inputs_With,
	Input::LifecycleInput::Fn as Lifecycle_Input,
	Row::LifecycleRow::Fn as Lifecycle_Row,
};
