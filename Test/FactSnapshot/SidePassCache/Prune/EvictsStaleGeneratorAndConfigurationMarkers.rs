//! # Test::FactSnapshot::SidePassCache::Prune::EvictsStaleGeneratorAndConfigurationMarkers: stale generator and configuration marker eviction
//!
//! ## Contract
//!
//! - `Fn`: stale generator/configuration identities miss with
//!   `Generator_Changed`/`Configuration_Changed` and prune evicts them.

/// Stale generator and configuration identities miss and prune evicts them.
#[test]
pub fn Fn() {
	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "owner-schema");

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

	let Outputs = {
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(Decision.Is_Hit());

		Decision.Outputs().to_vec()
	};

	let Stale_Generator = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Rest.Fact.SidePass"),

		Generator: String::from(
			"Rest.Fact.SidePass.lifecyclePhase@0:land.fact-side-pass-cache/1",
		),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Outputs),

		Outputs: Outputs.clone(),
	};

	let Stale_Generator_Key = Hosted::Stage::Cache::Identity::New(
		SidePassCache::Namespace,
		Kind.Name(),
		"Rest.Fact.SidePass.lifecyclePhase@0:land.fact-side-pass-cache/1",
	)
	.With_Input(&Input)
	.With_Configuration(&Kind.Configuration_Digest())
	.Key()
	.expect("stale generator key");

	Manager
		.Write(&Stale_Generator_Key, &Stale_Generator)
		.expect("write stale generator marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Generator_Changed);
	}

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, Input.clone()),
			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale generator marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),
			Why_Rebuilt::Cold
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

	let Stale_Configuration = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Rest.Fact.SidePass"),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: String::from("old-configuration"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Outputs),

		Outputs: Outputs.clone(),
	};

	let Stale_Configuration_Key = Hosted::Stage::Cache::Identity::New(
		SidePassCache::Namespace,
		Kind.Name(),
		&Kind.Generator(),
	)
	.With_Input(&Input)
	.With_Configuration("old-configuration")
	.Key()
	.expect("stale configuration key");

	Manager
		.Write(&Stale_Configuration_Key, &Stale_Configuration)
		.expect("write stale configuration marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Configuration_Changed);
	}

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, Input.clone()),
			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale configuration marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),
			Why_Rebuilt::Cold
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Stage::Why_Rebuilt;
use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::{
	Cache::PruneManager::Fn as Prune_Manager,
	Cache::SnapshotOf::Fn as Snapshot_Of,
	Input::InputsWith::Fn as Inputs_With,
	Input::LifecycleInput::Fn as Lifecycle_Input,
	Row::LifecycleRow::Fn as Lifecycle_Row,
};
