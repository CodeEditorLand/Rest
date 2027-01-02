//! # Test::FactSnapshot::SidePassCache::Prune::ValidatesMarkerOutputsAndEnvelopeIdentity: marker output and envelope identity validation
//!
//! ## Contract
//!
//! - `Fn`: empty outputs, wrong output selector, wrong output digest and a
//!   stale envelope key over a current payload all miss and are evicted by
//!   prune; `Record` heals each.

/// Empty outputs, wrong selectors or digests and stale envelope keys miss and
/// are evicted.
#[test]
pub fn Fn() {
	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "output-envelope");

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

	let Key = Cache_Key(Kind, &Input);

	let Empty_Outputs = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: SidePassCache::Stage.to_string(),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: String::new(),

		Outputs: Vec::new(),
	};

	Manager.Write(&Key, &Empty_Outputs).expect("write empty outputs marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);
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

	assert!(Report.Dead >= 1, "empty outputs marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),
			Why_Rebuilt::Cold
		);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input,
			Some(&Snap),
			None
		));
	}

	let Wrong_Output = vec![Hosted::Stage::Cache::Output {
		At: String::from("fact:Rest.Fact.SidePass.other#Output"),

		Digest: Outputs[0].Digest.clone(),
	}];

	let Wrong_Selector = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: SidePassCache::Stage.to_string(),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Wrong_Output),

		Outputs: Wrong_Output,
	};

	Manager.Write(&Key, &Wrong_Selector).expect("write wrong selector marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);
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

	assert!(Report.Dead >= 1, "wrong selector marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),
			Why_Rebuilt::Cold
		);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input,
			Some(&Snap),
			None
		));
	}

	let Wrong_Digest = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: SidePassCache::Stage.to_string(),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: String::from("wrong-output-digest"),

		Outputs: Outputs.clone(),
	};

	Manager.Write(&Key, &Wrong_Digest).expect("write wrong digest marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Unknown);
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

	assert!(Report.Dead >= 1, "wrong output digest marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),
			Why_Rebuilt::Cold
		);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input,
			Some(&Snap),
			None
		));
	}

	let Stale_Envelope_Key = Hosted::Stage::Cache::Identity::New(
		SidePassCache::Namespace,
		Kind.Name(),
		"Rest.Fact.SidePass.lifecyclePhase@0:land.fact-side-pass-cache/1",
	)
	.With_Input(&Input)
	.With_Configuration(&Kind.Configuration_Digest())
	.Key()
	.expect("stale envelope key");

	let Current_Payload = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: SidePassCache::Stage.to_string(),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Outputs),

		Outputs: Outputs.clone(),
	};

	Manager
		.Write(&Stale_Envelope_Key, &Current_Payload)
		.expect("write stale envelope key marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Unknown);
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

	assert!(Report.Dead >= 1, "stale envelope key marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),
			Why_Rebuilt::Cold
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
