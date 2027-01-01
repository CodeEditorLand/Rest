//! # Test::FactScanCache::ShardMigration: sharded migration, repair, rollback and equivalence
//!
//! ## Contract
//!
//! - Cold and warm sharded scans produce the same outcome snapshot as the
//!   uncached baseline and the expected cache counters; per-shard record counts
//!   match the source groups (manifest in Other, file records in each group's
//!   shard).
//! - Collecting all shard records into one legacy `records.redb` and running a
//!   warm scan adopts the legacy cache through `Cache::Migration::Migrate`
//!   without recomputation: every file is an index hit, no parse or cache write
//!   happens, per-shard counts are preserved, the legacy file is removed and
//!   `Verify`/`Migrate` reruns report no repairs and `Migrated == 0`.
//! - Partial shard records left beside a legacy file (interrupted migration)
//!   are adopted idempotently: identical records are no-ops and the warm scan
//!   still equals the baseline.
//! - A legacy cache with a corrupt manifest and a corrupt current-version index
//!   record is repaired during migration: the corrupt index is removed, the
//!   manifest is rebuilt from valid legacy index records, and valid records are
//!   adopted into their shards.
//! - `Cache::Migration::Verify` repairs a corrupt shard manifest and removes a
//!   corrupt shard index; the next warm scan heals the missing index from the
//!   unchanged contribution record and equals the baseline.
//! - Per-shard GC removes unreferenced records only in the mutated shards and
//!   records their compaction verdicts; a tiny per-shard prune budget evicts
//!   every shard's records within budget and records per-shard reports.
//!
//! ## Limits
//!
//! - Scratch trees live under the OS temp directory; no test touches the pinned
//!   Editor tree, the store or `Generated/Fact`.

use LibraryRest::Fact::{
	Analysis::Kinds::Defaults,
	Scan::{Cache, Partial},
};

use super::Support::{
	Index_Key,
	Manifest_Key,
	Manifest_Paths,
	Open_Session,
	Record_Count,
	Scratch,
	Shard_Configuration,
	Shard_Count,
	Snapshot,
};

const FILES: usize = 6;

const SYMBOL_FILES: usize = 3;

const RECORDS: usize = FILES + FILES + SYMBOL_FILES + 1;

fn Populate(Scratch: &Scratch) {

	Scratch.Write(
		"vs/base/common/a.ts",

		"export const enum ChannelIDs {\n\tTerminal = 'terminal',\n\tLog = \
		 'log',\n}\n\nexport const TERMINAL_CHANNEL_NAME = 'terminal';\n\n\
		 export function activate():void {\n\tregisterCommand('sample.command', \
		 () => {});\n\tregisterChannel('terminal');\n}\n",
	);

	Scratch.Write(
		"vs/editor/common/b.ts",

		"import { ChannelIDs } from './a';\n\nexport const LOG_CHANNEL = \
		 ChannelIDs.Log;\n\nexport function use():string {\n\treturn \
		 LOG_CHANNEL;\n}\n",
	);

	Scratch.Write(
		"vs/platform/common/c.ts",

		"export function plain():number {\n\treturn 1;\n}\n",
	);

	Scratch.Write(
		"vs/workbench/common/d.ts",

		"export const enum State {\n\tReady = 'ready',\n\tBusy = 'busy',\n}\n\n\
		 export const READY_STATE = 'ready';\n",
	);

	Scratch.Write(
		"extensions/x/e.ts",

		"export function plain():number {\n\treturn 1;\n}\n",
	);

	Scratch.Write("vs/product/broken.ts", "export const = ;\n");
}

fn Stamp() -> Hosted::Derivation::Incremental::Stamp {

	Hosted::Derivation::Incremental::Stamp {
		Size: 1,

		Modified: 1,

		Modified_Nanos: 0,

		Change: 1,

		Change_Nanos: 0,

		Created: 0,

		Created_Nanos: 0,

		File_ID: 1,

		Volume: 1,

		Attributes: 0,

		Is_File: true,

		Trusted: true,
	}
}

fn Store_Envelope(
	Key: &str,

	Version: &str,

	Relative: &str,

	Content: &str,

	Kinds: &str,

	Enums: &str,

	Payload: Vec<u8>,
) -> Store::Cache::FactScan::Record::Envelope {

	Store::Cache::FactScan::Record::Envelope {
		Schema: Hosted::FactScan::Schema.to_string(),

		Key: String::from(Key),

		Version: String::from(Version),

		Relative: String::from(Relative),

		Content_SHA256: String::from(Content),

		Kinds_SHA256: String::from(Kinds),

		Enums_SHA256: String::from(Enums),

		Payload,
	}
}

fn Rest_Envelope(
	Key: &str,

	Version: &str,

	Relative: &str,

	Content: &str,

	Kinds: &str,

	Enums: &str,

	Data: Cache::Record::Data,
) -> Store::Cache::FactScan::Record::Envelope {

	let Payload = Cache::Record::Codec::Encode(&Data).expect("encode payload");

	Store_Envelope(Key, Version, Relative, Content, Kinds, Enums, Payload)
}

fn Write_File_To_Legacy(
	Session: &Store::Cache::FactScan::Session::FactScanSession,

	Version: &str,

	Relative: &str,

	Content: &str,

	Needs_Symbols: bool,

	Kinds: &str,

	Enums: &str,
) {

	let Index_Key = Cache::Key::Index::Fn(Version, Relative);

	let Entry = Cache::Index::Entry {
		Stamp: Stamp(),

		Needs_Symbols,

		Scanned: true,

		Skipped: false,
	};

	assert_eq!(
		Session.Write(&Rest_Envelope(
			&Index_Key,

			Version,

			Relative,

			Content,

			"",

			"",

			Cache::Record::Data::Index(Entry),
		)),

		Ok(true)
	);

	let Contribution_Key =
		Cache::Key::Contribution::Fn(Version, Relative, Content, Kinds, Enums);

	let mut Part = Partial::ScanPartial::default();

	Part.Scanned = 1;

	assert_eq!(
		Session.Write(&Rest_Envelope(
			&Contribution_Key,

			Version,

			Relative,

			Content,

			Kinds,

			Enums,

			Cache::Record::Data::Contribution(Part),
		)),

		Ok(true)
	);

	if Needs_Symbols {
		let Symbols_Key = Cache::Key::Symbols::Fn(Version, Relative, Content);

		assert_eq!(
			Session.Write(&Rest_Envelope(
				&Symbols_Key,

				Version,

				Relative,

				Content,

				"",

				"",

				Cache::Record::Data::Symbols {
					Enums: Vec::new(),

					Consts: Vec::new(),
				},
			)),

			Ok(true)
		);
	}
}

#[test]
fn Sharded_Cold_Warm_And_Legacy_Adoption_Equivalence() {

	let Scratch = Scratch::New("shard-migration");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Enabled = Scratch.Config(true);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Cold = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Cold), Baseline);

	assert_eq!(Cold.Stats.Cached, 0);

	assert_eq!(Cold.Stats.Parsed, FILES);

	assert_eq!(Cold.Stats.Symbols_Parsed, SYMBOL_FILES);

	assert_eq!(Cold.Stats.Cache_Writes, FILES + SYMBOL_FILES);

	assert_eq!(Cold.Stats.Index_Hits, 0);

	assert_eq!(Cold.Stats.Index_Misses, FILES);

	assert_eq!(Cold.Stats.Index_Updates, FILES);

	assert_eq!(Cold.Stats.Manifest_Writes, 1);

	assert_eq!(Cold.Stats.Garbage_Collected, 0);

	assert_eq!(Cold.Stats.Pruned, 0);

	assert_eq!(Cold.Stats.Cache_Errors, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	assert_eq!(
		Shard_Count(
			&Scratch,

			Store::Cache::FactScan::Shard::FactScanShard::Base
		),

		3
	);

	assert_eq!(
		Shard_Count(
			&Scratch,

			Store::Cache::FactScan::Shard::FactScanShard::Editor
		),

		3
	);

	assert_eq!(
		Shard_Count(
			&Scratch,

			Store::Cache::FactScan::Shard::FactScanShard::Platform
		),

		2
	);

	assert_eq!(
		Shard_Count(
			&Scratch,

			Store::Cache::FactScan::Shard::FactScanShard::Workbench
		),

		3
	);

	assert_eq!(
		Shard_Count(
			&Scratch,

			Store::Cache::FactScan::Shard::FactScanShard::Extensions
		),

		2
	);

	assert_eq!(
		Shard_Count(
			&Scratch,

			Store::Cache::FactScan::Shard::FactScanShard::Other
		),

		3
	);

	let Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Warm), Baseline);

	assert_eq!(Warm.Stats.Cached, FILES);

	assert_eq!(Warm.Stats.Parsed, 0);

	assert_eq!(Warm.Stats.Symbols_Cached, SYMBOL_FILES);

	assert_eq!(Warm.Stats.Symbols_Parsed, 0);

	assert_eq!(Warm.Stats.Cache_Writes, 0);

	assert_eq!(Warm.Stats.Index_Hits, FILES);

	assert_eq!(Warm.Stats.Index_Misses, 0);

	assert_eq!(Warm.Stats.Index_Updates, 0);

	assert_eq!(Warm.Stats.Manifest_Writes, 0);

	assert_eq!(Warm.Stats.Bytes_Read, 0);

	assert_eq!(Warm.Stats.Bytes_Cached, Cold.Stats.Bytes_Read);

	assert_eq!(Warm.Stats.Garbage_Collected, 0);

	assert_eq!(Warm.Stats.Pruned, 0);

	assert_eq!(Warm.Stats.Cache_Errors, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// Save every shard record (relative, key, raw record bytes).
	let Config = Enabled.clone();

	let mut Saved: Vec<(String, String, Vec<u8>)> = Vec::new();

	let mut Shard_Counts: Vec<(
		Store::Cache::FactScan::Shard::FactScanShard,

		usize,
	)> = Vec::new();

	for Shard in Store::Cache::FactScan::Shard::All::Fn() {
		let Shard_Config =
			Store::Cache::FactScan::Shard::Configuration::Fn(&Config, Shard);

		Shard_Counts.push((
			Shard,

			Store::Cache::FactScan::Count::Fn(&Shard_Config)
				.expect("count shard"),
		));

		for Key in
			Store::Cache::FactScan::Keys::Fn(&Shard_Config).expect("shard keys")

		{
			let Envelope =
				Store::Cache::FactScan::Read::Fn(&Shard_Config, &Key)
					.expect("record envelope");

			let Bytes =
				Store::Cache::FactScan::Read_Raw::Fn(&Shard_Config, &Key)
					.expect("record bytes");

			Saved.push((Envelope.Relative, Key, Bytes));
		}
	}

	assert_eq!(Saved.len(), RECORDS);

	std::fs::remove_dir_all(&Scratch.Cache).expect("remove sharded cache");

	// Interrupted migration state: a subset of shard records already written
	// beside the legacy database must be adopted idempotently.
	{
		let Session = Store::Cache::FactScan::Shard::Session::Open(&Config)
			.expect("open partial shards");

		for (Relative, Key, Bytes) in Saved.iter().take(5) {
			assert_eq!(Session.Write_Raw(Relative, Key, Bytes), Ok(true));
		}

		assert_eq!(Session.Flush(), Ok(5));
	}

	{
		let Session = Store::Cache::FactScan::Session::Open(&Config)
			.expect("open legacy");

		for (_, Key, Bytes) in &Saved {
			assert_eq!(Session.Write_Raw(Key, Bytes), Ok(true));
		}

		assert_eq!(Session.Flush(), Ok(RECORDS));
	}

	assert!(Store::Cache::FactScan::Path::Fn(&Config).is_file());

	let Migrated_Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Migrated_Warm), Baseline);

	assert_eq!(Migrated_Warm.Stats.Cached, FILES);

	assert_eq!(Migrated_Warm.Stats.Parsed, 0);

	assert_eq!(Migrated_Warm.Stats.Symbols_Cached, SYMBOL_FILES);

	assert_eq!(Migrated_Warm.Stats.Symbols_Parsed, 0);

	assert_eq!(Migrated_Warm.Stats.Cache_Writes, 0);

	assert_eq!(Migrated_Warm.Stats.Index_Hits, FILES);

	assert_eq!(Migrated_Warm.Stats.Index_Misses, 0);

	assert_eq!(Migrated_Warm.Stats.Index_Updates, 0);

	assert_eq!(Migrated_Warm.Stats.Manifest_Writes, 0);

	assert_eq!(Migrated_Warm.Stats.Bytes_Read, 0);

	assert_eq!(Migrated_Warm.Stats.Garbage_Collected, 0);

	assert_eq!(Migrated_Warm.Stats.Pruned, 0);

	assert_eq!(Migrated_Warm.Stats.Cache_Errors, 0);

	assert!(!Store::Cache::FactScan::Path::Fn(&Config).is_file());

	assert!(Store::Cache::FactScan::Shard::Present::Fn(&Config));

	assert_eq!(Record_Count(&Scratch), RECORDS);

	for (Shard, Count) in &Shard_Counts {
		assert_eq!(Shard_Count(&Scratch, *Shard), *Count);
	}

	let Verified = Cache::Migration::Verify(&Config).expect("verify");

	assert_eq!(Verified.Paths, FILES);

	assert_eq!(Verified.Index_Repaired, 0);

	assert_eq!(Verified.Index_Removed, 0);

	assert!(!Verified.Manifest_Repaired);

	let Again = Cache::Migration::Migrate(&Config).expect("migrate rerun");

	assert_eq!(Again.Migrated, 0);

	assert_eq!(Again.Index_Repaired, 0);

	assert_eq!(Again.Index_Removed, 0);

	assert!(!Again.Manifest_Repaired);

	assert_eq!(Again.Paths, FILES);

	let After = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&After), Baseline);

	assert_eq!(After.Stats.Index_Hits, FILES);

	assert_eq!(After.Stats.Parsed, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);
}

#[test]
fn Migration_Repairs_Corrupt_Manifest_And_Index_From_Legacy() {

	let Scratch = Scratch::New("shard-migration-repair");

	let Config = Scratch.Config(true);

	let Version = Config.Version.clone();

	let Manifest_Key = super::Support::Manifest_Key(&Scratch);

	let Kinds = "kinds-m";

	let Enums = "enums-m";

	{
		let Session = Store::Cache::FactScan::Session::Open(&Config)
			.expect("open legacy");

		Write_File_To_Legacy(
			&Session,

			&Version,

			"vs/base/common/a.ts",

			"hash-a",

			true,

			Kinds,

			Enums,
		);

		Write_File_To_Legacy(
			&Session,

			&Version,

			"vs/editor/common/b.ts",

			"hash-b",

			false,

			Kinds,

			Enums,
		);

		let Bad_Relative = "vs/platform/common/bad.ts";

		let Bad_Key = Cache::Key::Index::Fn(&Version, Bad_Relative);

		assert_eq!(
			Session.Write(&Store_Envelope(
				&Bad_Key,

				&Version,

				Bad_Relative,

				"hash-bad",

				"",

				"",

				b"corrupt".to_vec(),
			)),

			Ok(true)
		);

		assert_eq!(
			Session.Write_Raw(&Manifest_Key, b"corrupt manifest"),

			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(7));
	}

	let Report =
		Cache::Migration::Migrate(&Config).expect("migrate and repair");

	assert_eq!(Report.Migrated, 7);

	assert_eq!(Report.Index_Removed, 1);

	assert_eq!(Report.Index_Repaired, 0);

	assert!(Report.Manifest_Repaired);

	assert_eq!(Report.Paths, 2);

	assert!(!Store::Cache::FactScan::Path::Fn(&Config).is_file());

	assert_eq!(
		Shard_Count(
			&Scratch,

			Store::Cache::FactScan::Shard::FactScanShard::Base
		),

		3
	);

	assert_eq!(
		Shard_Count(
			&Scratch,

			Store::Cache::FactScan::Shard::FactScanShard::Editor
		),

		2
	);

	assert_eq!(
		Shard_Count(
			&Scratch,

			Store::Cache::FactScan::Shard::FactScanShard::Platform
		),

		0
	);

	assert_eq!(
		Shard_Count(
			&Scratch,

			Store::Cache::FactScan::Shard::FactScanShard::Other
		),

		1
	);

	assert_eq!(Record_Count(&Scratch), 6);

	let Session = Cache::Store::Open::Fn(&Config).expect("open sharded");

	let Session = Session.expect("session");

	let Manifest_Record = Cache::Store::Read::Fn(&Session, "", &Manifest_Key)
		.expect("manifest record");

	let Paths = Cache::Record::Into_Index_Manifest(
		Manifest_Record,

		&Manifest_Key,

		&Version,
	)
	.expect("valid manifest");

	assert_eq!(
		Paths,

		vec![
			String::from("vs/base/common/a.ts"),

			String::from("vs/editor/common/b.ts"),
		]
	);

	let Base_Index_Key = Cache::Key::Index::Fn(&Version, "vs/base/common/a.ts");

	assert!(
		Cache::Store::Read::Fn(
			&Session,

			"vs/base/common/a.ts",

			&Base_Index_Key
		)
		.is_some()
	);

	let Bad_Key = Cache::Key::Index::Fn(&Version, "vs/platform/common/bad.ts");

	assert!(
		Cache::Store::Read::Fn(&Session, "vs/platform/common/bad.ts", &Bad_Key)
			.is_none()
	);
}

#[test]
fn Verify_Repairs_Corrupt_Shard_Manifest_And_Index_Then_Scan_Heals() {

	let Scratch = Scratch::New("shard-migration-verify");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Enabled = Scratch.Config(true);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let _ = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	{
		let Session = Open_Session(&Scratch);

		assert_eq!(
			Session.Write_Raw("", &Manifest_Key(&Scratch), b"corrupt manifest"),

			Ok(true)
		);

		assert_eq!(
			Session.Write_Raw(
				"vs/platform/common/c.ts",

				&Index_Key(&Scratch, "vs/platform/common/c.ts"),

				b"corrupt index",
			),

			Ok(true)
		);
	}

	let Report = Cache::Migration::Verify(&Enabled).expect("verify");

	assert!(Report.Manifest_Repaired);

	assert_eq!(Report.Index_Removed, 1);

	assert_eq!(Report.Index_Repaired, 0);

	assert_eq!(Report.Paths, FILES - 1);

	assert_eq!(Record_Count(&Scratch), RECORDS - 1);

	let Paths = Manifest_Paths(&Scratch).expect("repaired manifest");

	assert_eq!(Paths.len(), FILES - 1);

	assert!(!Paths.iter().any(|Each| Each == "vs/platform/common/c.ts"));

	let Healed = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Healed), Baseline);

	assert_eq!(Healed.Stats.Index_Hits, FILES - 1);

	assert_eq!(Healed.Stats.Index_Misses, 1);

	assert_eq!(Healed.Stats.Index_Updates, 1);

	assert_eq!(Healed.Stats.Manifest_Writes, 1);

	assert_eq!(Healed.Stats.Cached, FILES);

	assert_eq!(Healed.Stats.Parsed, 0);

	assert_eq!(Healed.Stats.Cache_Errors, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	let Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Warm), Baseline);

	assert_eq!(Warm.Stats.Index_Hits, FILES);

	assert_eq!(Warm.Stats.Index_Updates, 0);
}

#[test]
fn Per_Shard_GC_Prune_Budget_And_Reports() {

	let Scratch = Scratch::New("shard-migration-gc");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let mut Gc = Scratch.Config(true);

	Gc.Max_Bytes = 64 * 1024 * 1024;

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let _ = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	Scratch.Write(
		"vs/platform/common/c.ts",

		"export function plain():number {\n\treturn 2;\n}\n",
	);

	Scratch.Write(
		"extensions/x/e.ts",

		"export function plain():number {\n\treturn 3;\n}\n",
	);

	let Edited_Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Edited = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Edited), Edited_Baseline);

	assert_eq!(Edited.Stats.Garbage_Collected, 2);

	assert_eq!(Edited.Stats.Pruned, 0);

	assert_eq!(Edited.Stats.Cache_Errors, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	assert!(
		Cache::Store::Report::Fn(
			&Gc,

			Store::Cache::FactScan::Shard::FactScanShard::Platform
		)
		.is_some()
	);

	assert!(
		Cache::Store::Report::Fn(
			&Gc,

			Store::Cache::FactScan::Shard::FactScanShard::Extensions
		)
		.is_some()
	);

	assert!(
		Cache::Store::Report::Fn(
			&Gc,

			Store::Cache::FactScan::Shard::FactScanShard::Base
		)
		.is_none()
	);

	// A tiny per-shard budget evicts every shard's records and records
	// per-shard scheduler verdicts; the next scan still equals the baseline.
	let mut Tiny = Gc.clone();

	Tiny.Max_Bytes = 1;

	let Pruned = Scratch.Run(&Kinds, &Tiny);

	assert_eq!(Pruned.Stats.Pruned, RECORDS);

	assert_eq!(Pruned.Stats.Cache_Errors, 0);

	assert_eq!(Record_Count(&Scratch), 0);

	assert_eq!(Snapshot(&Pruned), Edited_Baseline);

	let Reports = Cache::Store::Report::All(&Tiny);

	assert!(Reports.iter().any(|(Shard, _)| {
		*Shard == Store::Cache::FactScan::Shard::FactScanShard::Base
	}));

	assert!(Reports.iter().any(|(Shard, _)| {
		*Shard == Store::Cache::FactScan::Shard::FactScanShard::Other
	}));

	let Rebuilt = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Rebuilt), Edited_Baseline);

	assert_eq!(Rebuilt.Stats.Cached, 0);

	assert_eq!(Rebuilt.Stats.Parsed, FILES);

	assert_eq!(Record_Count(&Scratch), RECORDS);
}
