//! # Test::FactSnapshot::SidePassCache::Store::UnaffectedByShardedFactCacheMigrationAndCompaction: side-pass cache unaffected by sharded fact-cache maintenance
//!
//! ## Contract
//!
//! - `Fn`: sharded fact-cache legacy migration, prune and compaction leave the
//!   side-pass marker, entries and stage-cache root untouched.

/// Sharded fact-cache migration, prune and compaction leave the side-pass cache
/// untouched.
#[test]
pub fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn(
		"rest-sidepass-cache",
		"fact-cache-shards",
	);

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

	let Entries_Before = Manager.Entries().len();

	let Metrics_Before = Hosted::Cache::Metrics::Shared().Snapshot();

	let Config = Hosted::FactScan::Configuration::FactScanConfigurationRow {
		Enabled: true,

		Directory: Root.join("fact-cache"),

		Max_Bytes: Hosted::FactScan::Configuration::Default_Max_Bytes,

		Batch_Records: Hosted::FactScan::Configuration::Default_Batch_Records,

		Batch_Bytes: Hosted::FactScan::Configuration::Default_Batch_Bytes,

		Version: String::from("rest-sidepass-factcache-test/1"),

		Threads: 1,
	};

	let Envelope = Store::Cache::FactScan::Record::Envelope {
		Schema: Hosted::FactScan::Schema.to_string(),

		Key: String::from("legacy-key"),

		Version: Config.Version.clone(),

		Relative: String::from("src/vs/base/common/a.ts"),

		Content_SHA256: String::from("content-sha"),

		Kinds_SHA256: String::new(),

		Enums_SHA256: String::new(),

		Payload: b"payload".to_vec(),
	};

	{
		let Legacy = Store::Cache::FactScan::Session::Open(&Config)
			.expect("open legacy cache");

		assert!(Legacy.Write(&Envelope).expect("write legacy record"));

		assert_eq!(Legacy.Flush().expect("flush legacy record"), 1);
	}

	assert!(Store::Cache::FactScan::Path::Fn(&Config).is_file());

	let Migrated = LibraryRest::Fact::Scan::Cache::Migration::Migrate(&Config)
		.expect("migrate fact cache");

	assert!(Migrated.Migrated >= 1);

	assert!(!Store::Cache::FactScan::Path::Fn(&Config).is_file());

	assert!(Store::Cache::FactScan::Shard::Present::Fn(&Config));

	let Clock = Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000);

	let _ = LibraryRest::Fact::Scan::Cache::Store::Prune::Fn(&Config, &Clock)
		.expect("prune fact cache");

	let _ = LibraryRest::Fact::Scan::Cache::Store::Compact::One(
		&Config,
		Store::Cache::FactScan::Shard::FactScanShard::Base,
	)
	.expect("compact fact cache");

	let Metrics_After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(
		Metrics_After.Migration_Migrated
			>= Metrics_Before.Migration_Migrated + 1,
		"sharded fact-cache migration is recorded in the shared cache metrics"
	);

	assert!(
		Hosted::Cache::Metrics::Shards()
			.iter()
			.any(|Row| Row.Label == "fact-cache/Base"),
		"per-shard fact-cache metrics are recorded under the Base shard label"
	);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit(),
			"fact-cache migration/prune/compact leave the side-pass hit intact"
		);
	}

	assert_eq!(Manager.Entries().len(), Entries_Before);

	{
		let Snap = Snapshot_Of(&Store);

		let Report = SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, Input.clone()),
			Some(&Snap),
		);

		assert_eq!(Report.Dead, 0);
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
