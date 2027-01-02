//! # Test::FactSnapshot::SidePassCache::Store::StoreShardMigrationSealAndSchemaAudit: unsealed store migration, manifest tamper reseal and schema audit
//!
//! ## Contract
//!
//! - `Fn`: unsealed-store shard migration, shard manifest tamper/reseal and
//!   `Seal::All` preserve the side-pass hit because the marker verifies
//!   family tables, not manifests.

/// Store shard migration, manifest tamper/reseal and seal-all preserve the side-pass hit.
#[test]
pub fn Fn() {
	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "shard-seal");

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

	assert!(
		!Store::Shard::Verify::Fn(&Store).expect("verify unsealed").is_empty()
	);

	assert!(Store::Shard::Migrate::Fn(&Store).expect("adopt manifests") > 0);

	assert!(
		Store::Shard::Verify::Fn(&Store).expect("verify adopted").is_empty()
	);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit(),
			"shard migration preserves the side-pass hit"
		);
	}

	assert_eq!(Store::Shard::Migrate::Fn(&Store).expect("migrate again"), 0);

	assert_eq!(Store::Shard::Seal::All::Fn(&Store).expect("seal all"), 0);

	Store::Foundation::Family::Write_Metadata::Fn(
		&Store,
		"Metadata/shard/Upstream",
		&serde_json::json!({
			"Digest":"tampered",
			"Families":0,
			"Schema":Store::Shard::Seal::Schema,
			"Scope":"global",
			"Shard":"Upstream",
		}),
	)
	.expect("tamper shard manifest");

	assert!(
		!Store::Shard::Verify::Fn(&Store).expect("verify tampered").is_empty()
	);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit(),
			"shard manifest drift is not a side-pass output change"
		);
	}

	assert!(Store::Shard::Seal::All::Fn(&Store).expect("reseal") > 0);

	assert!(
		Store::Shard::Verify::Fn(&Store).expect("verify resealed").is_empty()
	);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::{
	Cache::PruneManager::Fn as Prune_Manager,
	Cache::SnapshotOf::Fn as Snapshot_Of,
	Input::LifecycleInput::Fn as Lifecycle_Input,
	Row::LifecycleRow::Fn as Lifecycle_Row,
};
