//! # Test::FactScanCache::IndexGarbageCollect: content-addressed record GC and
//! stale-generation integration with the per-file index
//!
//! ## Contract
//!
//! - With pruning enabled (`Max_Bytes > 0`) a cold scan keeps every live record
//!   (`Garbage_Collected == 0`, `Record_Count == RECORDS`); a warm scan keeps
//!   them too and reports every file as an index hit.
//! - Editing a file re-collects it, keeps the new index/contribution/symbol
//!   records and GC removes the old unreferenced content-addressed records
//!   (`Garbage_Collected == 1` for a plain module; `6` for an enum edit that
//!   changes all contribution keys and the edited file's symbol record); the
//!   live record count returns to `RECORDS` and the outcome equals the uncached
//!   run.
//! - Removing a file drops its index record and GC removes its unreferenced
//!   contribution record; renaming a file removes the old path's index,
//!   contribution and symbol records and keeps the new path's records; the live
//!   record count equals the reduced tree and warm scans stay fully indexed.
//! - A corrupt manifest or index record is healed by the scan and GC removes
//!   nothing live; standalone GC skips a corrupt manifest (`Ok(0)`) and removes
//!   a valid current-generation orphan record, leaving the cache equivalent.
//! - Partial GC with `Limit 1` removes one unreferenced record and leaves live
//!   records readable and warm scans byte-identical; a later call finishes the
//!   GC and is idempotent. GC is disabled when `Max_Bytes == 0`.
//! - A collector-version switch keeps the old generation out of GC (stale
//!   generations stay with `Prune`): `Garbage_Collected == 0`, `Pruned ==
//!   RECORDS`, and only the current generation remains.
//!
//! ## Limits
//!
//! - Scratch trees live under the OS temp directory; no test touches the pinned
//!   Editor tree, the store or `Generated/Fact`.

use LibraryRest::Fact::{Analysis::Kinds::Defaults, Scan::Cache};

use super::Support::{
	Digests,
	FILES,
	Index_Key,
	Manifest_Key,
	Open_Session,
	Populate,
	RECORDS,
	Record_Count,
	SYMBOL_FILES,
	Scratch,
	Snapshot,
};

fn Collecting(
	Scratch: &Scratch,
) -> Hosted::FactScan::Configuration::FactScanConfigurationRow {

	let mut Config = Scratch.Config(true);

	Config.Max_Bytes = 64 * 1024 * 1024;

	Config
}

#[test]
fn Unreferenced_Removed_And_Live_Retained() {

	let Scratch = Scratch::New("index-gc-live");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Gc = Collecting(&Scratch);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Cold = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Cold), Baseline);

	assert_eq!(Cold.Stats.Garbage_Collected, 0);

	assert_eq!(Cold.Stats.Pruned, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	let Warm = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Warm), Baseline);

	assert_eq!(Warm.Stats.Index_Hits, FILES);

	assert_eq!(Warm.Stats.Garbage_Collected, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// Editing a plain module replaces its contribution record; GC removes the
	// old content-addressed record and keeps every live record.
	Scratch.Write(
		"vs/product/c.ts",

		"export function plain():number {\n\treturn 42;\n}\n",
	);

	let Edited_Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Edited = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Edited), Edited_Baseline);

	assert_eq!(Edited.Stats.Garbage_Collected, 1);

	assert_eq!(Edited.Stats.Pruned, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	let Warm_Edited = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Warm_Edited), Edited_Baseline);

	assert_eq!(Warm_Edited.Stats.Index_Hits, FILES);

	assert_eq!(Warm_Edited.Stats.Parsed, 0);

	assert_eq!(Warm_Edited.Stats.Garbage_Collected, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// Editing an enum value changes the merged enum/const digest: every
	// contribution key and the edited file's symbol key become unreferenced;
	// GC removes the six old records and keeps the live ones.
	Scratch.Write(
		"vs/product/a.ts",

		"export const enum ChannelIDs {\n\tTerminal = 'terminal-v2',\n\tLog = \
		 'log',\n}\n\nexport const TERMINAL_CHANNEL_NAME = 'terminal';\n\n\
		 export function activate():void {\n\tregisterCommand('sample.command', \
		 () => {});\n\tregisterChannel('terminal');\n}\n",
	);

	let Enum_Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Enum_Edited = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Enum_Edited), Enum_Baseline);

	assert_eq!(Enum_Edited.Stats.Cached, 0);

	assert_eq!(Enum_Edited.Stats.Parsed, FILES);

	assert_eq!(Enum_Edited.Stats.Garbage_Collected, 6);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	let Warm_Enum = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Warm_Enum), Enum_Baseline);

	assert_eq!(Warm_Enum.Stats.Index_Hits, FILES);

	assert_eq!(Warm_Enum.Stats.Cached, FILES);

	assert_eq!(Warm_Enum.Stats.Parsed, 0);

	assert_eq!(Warm_Enum.Stats.Symbols_Parsed, 0);

	assert_eq!(Warm_Enum.Stats.Garbage_Collected, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);
}

#[test]
fn Removed_And_Renamed_Records_Collected() {

	let Scratch = Scratch::New("index-gc-paths");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Gc = Collecting(&Scratch);

	let _ = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// Removed file: its index record is removed by the scan and its
	// contribution record by GC.
	std::fs::remove_file(Scratch.Src.join("vs/product/c.ts"))
		.expect("remove c.ts");

	let Removed_Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Removed = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Removed), Removed_Baseline);

	assert_eq!(Removed.Stats.Removed, 1);

	assert_eq!(Removed.Stats.Garbage_Collected, 1);

	assert_eq!(Record_Count(&Scratch), RECORDS - 2);

	let Warm_Removed = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Warm_Removed), Removed_Baseline);

	assert_eq!(Warm_Removed.Stats.Index_Hits, FILES - 1);

	assert_eq!(Warm_Removed.Stats.Parsed, 0);

	assert_eq!(Warm_Removed.Stats.Garbage_Collected, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS - 2);

	// Renamed file: old path's index is removed and its contribution and
	// symbol records are collected; the new path's records are live.
	let A_Text = std::fs::read_to_string(Scratch.Src.join("vs/product/a.ts"))
		.expect("read a.ts");

	std::fs::remove_file(Scratch.Src.join("vs/product/a.ts"))
		.expect("remove a.ts");

	Scratch.Write("vs/product/renamed.ts", &A_Text);

	let Renamed_Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Renamed = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Renamed), Renamed_Baseline);

	assert_eq!(Renamed.Stats.Removed, 1);

	assert_eq!(Renamed.Stats.Renamed, 1);

	assert_eq!(Renamed.Stats.Garbage_Collected, 2);

	assert_eq!(Record_Count(&Scratch), RECORDS - 2);

	let Warm_Renamed = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Warm_Renamed), Renamed_Baseline);

	assert_eq!(Warm_Renamed.Stats.Index_Hits, FILES - 1);

	assert_eq!(Warm_Renamed.Stats.Parsed, 0);

	assert_eq!(Warm_Renamed.Stats.Garbage_Collected, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS - 2);
}

#[test]
fn Corrupt_Manifest_And_Index_Tolerance() {

	let Scratch = Scratch::New("index-gc-corrupt");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Gc = Collecting(&Scratch);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let _ = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// Corrupt manifest: the scan heals it and GC keeps every live record.
	{
		let Session = Open_Session(&Scratch);

		assert_eq!(
			Session.Write_Raw("", &Manifest_Key(&Scratch), b"corrupt manifest"),

			Ok(true)
		);
	}

	let Healed_Manifest = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Healed_Manifest), Baseline);

	assert_eq!(Healed_Manifest.Stats.Manifest_Writes, 1);

	assert_eq!(Healed_Manifest.Stats.Index_Hits, FILES);

	assert_eq!(Healed_Manifest.Stats.Garbage_Collected, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// Corrupt index record: the scan reads and heals that file, GC keeps all
	// live records.
	{
		let Session = Open_Session(&Scratch);

		assert_eq!(
			Session.Write_Raw(
				"vs/product/c.ts",

				&Index_Key(&Scratch, "vs/product/c.ts"),

				b"corrupt index",
			),

			Ok(true)
		);
	}

	let Healed_Index = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Healed_Index), Baseline);

	assert_eq!(Healed_Index.Stats.Index_Hits, FILES - 1);

	assert_eq!(Healed_Index.Stats.Index_Misses, 1);

	assert_eq!(Healed_Index.Stats.Index_Updates, 1);

	assert_eq!(Healed_Index.Stats.Garbage_Collected, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// Standalone GC on the clean cache removes nothing.
	let (Kinds_Digest, Enums_Digest) = Digests(&Scratch);

	assert_eq!(
		Cache::Garbage_Collect::Fn(&Gc, &Kinds_Digest, &Enums_Digest, 0),

		Ok(0)
	);

	// A valid current-generation orphan record is removed by standalone GC;
	// live records stay.
	{
		let Session = Open_Session(&Scratch);

		let Orphan = Store::Cache::FactScan::Record::Envelope {
			Schema: Hosted::FactScan::Schema.to_string(),

			Key: String::from("orphan-gc-key"),

			Version: Gc.Version.clone(),

			Relative: String::from("vs/product/orphan.ts"),

			Content_SHA256: String::from("orphan-content"),

			Kinds_SHA256: String::new(),

			Enums_SHA256: String::new(),

			Payload: b"orphan".to_vec(),
		};

		assert_eq!(Session.Write(&Orphan), Ok(true));
	}

	assert_eq!(Record_Count(&Scratch), RECORDS + 1);

	assert_eq!(
		Cache::Garbage_Collect::Fn(&Gc, &Kinds_Digest, &Enums_Digest, 0),

		Ok(1)
	);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// Corrupt manifest: standalone GC skips instead of guessing liveness.
	{
		let Session = Open_Session(&Scratch);

		assert_eq!(
			Session.Write_Raw("", &Manifest_Key(&Scratch), b"corrupt manifest"),

			Ok(true)
		);
	}

	assert_eq!(
		Cache::Garbage_Collect::Fn(&Gc, &Kinds_Digest, &Enums_Digest, 0),

		Ok(0)
	);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	let Healed = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Healed), Baseline);

	assert_eq!(Record_Count(&Scratch), RECORDS);
}

#[test]
fn Partial_Garbage_Collection_Is_Safe() {

	let Scratch = Scratch::New("index-gc-partial");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	// GC is disabled when pruning is disabled (`Max_Bytes == 0`).
	let Enabled = Scratch.Config(true);

	let Gc = Collecting(&Scratch);

	let _ = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// Two content edits with GC disabled leave three unreferenced records:
	// the old c contribution, old d contribution and old d symbol. Appending
	// a function keeps the enum/const table digest unchanged.
	Scratch.Write(
		"vs/product/c.ts",

		"export function plain():number {\n\treturn 42;\n}\n",
	);

	Scratch.Write(
		"vs/product/d.ts",

		"export const enum State {\n\tReady = 'ready',\n\tBusy = 'busy',\n}\n\n\
		 export const READY_STATE = 'ready';\n\n\
		 export function extra():number {\n\treturn 1;\n}\n",
	);

	let Edited_Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Edited = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Edited), Edited_Baseline);

	assert_eq!(Edited.Stats.Garbage_Collected, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS + 3);

	let (Kinds_Digest, Enums_Digest) = Digests(&Scratch);

	let Session = Open_Session(&Scratch);

	let Reference = Cache::Garbage_Collect::Reference::From_Cache(
		&Session,

		&Enabled,

		&Kinds_Digest,

		&Enums_Digest,
	)
	.expect("reference from manifest and index");

	assert_eq!(Reference.Keys().len(), RECORDS);

	// Partial GC: one unreferenced record removed; live records and the warm
	// scan outcome are untouched.
	assert_eq!(
		Cache::Garbage_Collect::Collect(&Session, Reference.Keys(), 1),

		Ok(1)
	);

	drop(Session);

	assert_eq!(Record_Count(&Scratch), RECORDS + 2);

	let After_Partial = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&After_Partial), Edited_Baseline);

	assert_eq!(After_Partial.Stats.Index_Hits, FILES);

	assert_eq!(After_Partial.Stats.Cached, FILES);

	assert_eq!(After_Partial.Stats.Parsed, 0);

	assert_eq!(After_Partial.Stats.Symbols_Parsed, 0);

	assert_eq!(After_Partial.Stats.Garbage_Collected, 0);

	// Finish the GC; a repeated call is idempotent and the warm scan with GC
	// enabled stays equivalent.
	let Session = Open_Session(&Scratch);

	let Reference = Cache::Garbage_Collect::Reference::From_Cache(
		&Session,

		&Enabled,

		&Kinds_Digest,

		&Enums_Digest,
	)
	.expect("reference from manifest and index");

	assert_eq!(
		Cache::Garbage_Collect::Collect(&Session, Reference.Keys(), 0),

		Ok(2)
	);

	drop(Session);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	let Session = Open_Session(&Scratch);

	assert_eq!(
		Cache::Garbage_Collect::Collect(&Session, Reference.Keys(), 0),

		Ok(0)
	);

	drop(Session);

	let Warm = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Warm), Edited_Baseline);

	assert_eq!(Warm.Stats.Index_Hits, FILES);

	assert_eq!(Warm.Stats.Garbage_Collected, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);
}

#[test]
fn Stale_Generation_Stays_With_Prune() {

	let Scratch = Scratch::New("index-gc-generation");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Gc = Collecting(&Scratch);

	let mut Switched = Gc.clone();

	Switched.Version = String::from("fact-scan-test/2");

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Cold = Scratch.Run(&Kinds, &Gc);

	assert_eq!(Snapshot(&Cold), Baseline);

	assert_eq!(Cold.Stats.Garbage_Collected, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// The version switch writes the new generation; the old generation is
	// stale-generation pruning's job (`Prune`), not GC's current-generation
	// removal, so the counters stay separate and only the new generation
	// remains.
	let Version_Run = Scratch.Run(&Kinds, &Switched);

	assert_eq!(Snapshot(&Version_Run), Baseline);

	assert_eq!(Version_Run.Stats.Index_Hits, 0);

	assert_eq!(Version_Run.Stats.Cached, 0);

	assert_eq!(Version_Run.Stats.Parsed, FILES);

	assert_eq!(Version_Run.Stats.Symbols_Parsed, SYMBOL_FILES);

	assert_eq!(Version_Run.Stats.Garbage_Collected, 0);

	assert_eq!(Version_Run.Stats.Pruned, RECORDS);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	let Warm = Scratch.Run(&Kinds, &Switched);

	assert_eq!(Snapshot(&Warm), Baseline);

	assert_eq!(Warm.Stats.Index_Hits, FILES);

	assert_eq!(Warm.Stats.Garbage_Collected, 0);

	assert_eq!(Warm.Stats.Pruned, 0);
}
