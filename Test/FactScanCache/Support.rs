//! # Test::FactScanCache::Support: scratch tree, fixtures and outcome snapshot
//!
//! ## Contract
//!
//! - `Scratch`: an isolated temp tree with `src/` (candidate files) and
//!   `cache/` (the cache directory), removed on drop.
//! - `Populate`: writes five candidate modules: four valid modules (two with
//!   `enum `/`const ` declarations, one using an imported enum member, one
//!   plain) and one syntax-error module that the collector must count as
//!   `Skipped`.
//! - `Snapshot`: serializes every table of a scan outcome (not `Stats`) so two
//!   runs can be compared byte for byte.
//!
//! ## Limits
//!
//! - Scratch directories live under the OS temp dir, never under the repo.
//! - Snapshots omit `Stats` because its timings differ between runs.

use std::path::{Path, PathBuf};

use LibraryRest::Fact::{
	Analysis::Kinds::Defaults,
	Scan::{Cache, Outcome, Run},
};

/// Candidate files written by `Populate` (including one syntax-error module).
pub const FILES: usize = 5;

/// Valid modules written by `Populate` (the rest is the skipped module).
pub const SCANNED: usize = 4;

/// Modules the symbol pre-pass parses: the two `enum ` declaration files plus
/// `b.ts`, which contains `const ` and a quoted import.
pub const SYMBOL_FILES: usize = 3;

/// Records a cold scan writes: one contribution and one index entry per
/// candidate file, one symbol record per symbol-bearing file and one manifest.
pub const RECORDS: usize = FILES + FILES + SYMBOL_FILES + 1;

/// One isolated scratch tree.
pub struct Scratch {

	pub Root: PathBuf,

	pub Src: PathBuf,

	pub Cache: PathBuf,

	_Guard: TestSupport::Scratch::Temp::Guard,
}

impl Scratch {

	/// Create an empty scratch tree.
	pub fn New(Name: &str) -> Self {
		let Guard =
			TestSupport::Scratch::Temp::Fn("land-fact-scan-cache", Name);

		let Root = Guard.Root.clone();

		let Src = Root.join("src");

		std::fs::create_dir_all(&Src).expect("create scratch src");

		let Cache = Root.join("cache");

		Scratch { Root, Src, Cache, _Guard: Guard }
	}

	/// Write one candidate module under `src/`.
	pub fn Write(&self, Relative: &str, Text: &str) {
		TestSupport::Scratch::Write::Fn(&self.Src, Relative, Text);
	}

	/// The scan layout pointing at this scratch tree.
	pub fn Layout(&self) -> LibraryRest::Layout::RestLayoutRow {
		LibraryRest::Layout::RestLayoutRow {
			Dependency: {
				let Eliminated: &'static str = Box::leak(
					self.Root.to_string_lossy().into_owned().into_boxed_str(),
				);

				Eliminated
			},

			Target: "",

			Source: {
				let Eliminated: &'static str =
					Box::leak(String::from("src").into_boxed_str());

				Eliminated
			},

			Out: "",

			Extension: "",
		}
	}

	/// The test cache configuration: explicit directory and version, pruning
	/// disabled, global pool.
	pub fn Config(
		&self,

		Enabled: bool,
	) -> Hosted::FactScan::Configuration::FactScanConfigurationRow {
		Hosted::FactScan::Configuration::FactScanConfigurationRow {
			Enabled,

			Directory: self.Cache.clone(),

			Max_Bytes: 0,

			Batch_Records:
				Hosted::FactScan::Configuration::Default_Batch_Records,

			Batch_Bytes: Hosted::FactScan::Configuration::Default_Batch_Bytes,

			Version: String::from("fact-scan-test/1"),

			Threads: 0,
		}
	}

	/// Run the scan with `Kinds` and `Config`.
	pub fn Run(
		&self,

		Kinds: &[Store::Knowledge::FactKind::Type],

		Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
	) -> Outcome::ScanOutcomeRow {
		let Layout = self.Layout();

		Run::With::Configured(&Layout, Kinds, Config).expect("scan succeeds")
	}

	/// Run the scan with the default kinds and return the outcome snapshot.
	pub fn Snapshot(
		&self,

		Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
	) -> String {
		let Kinds = Defaults::Fn();

		Snapshot(&self.Run(&Kinds, Config))
	}
}

/// Write the standard five-module fixture tree.
pub fn Populate(Scratch: &Scratch) {

	Scratch.Write(
		"vs/product/a.ts",

		"export const enum ChannelIDs {\n\tTerminal = 'terminal',\n\tLog = \
		 'log',\n}\n\nexport const TERMINAL_CHANNEL_NAME = 'terminal';\n\n\
		 export function activate():void {\n\tregisterCommand('sample.command', \
		 () => {});\n\tregisterChannel('terminal');\n}\n",
	);

	Scratch.Write(
		"vs/product/b.ts",

		"import { ChannelIDs } from './a';\n\nexport const LOG_CHANNEL = \
		 ChannelIDs.Log;\n\nexport function use():string {\n\treturn \
		 LOG_CHANNEL;\n}\n",
	);

	Scratch.Write(
		"vs/product/c.ts",

		"export function plain():number {\n\treturn 1;\n}\n",
	);

	Scratch.Write(
		"vs/product/d.ts",

		"export const enum State {\n\tReady = 'ready',\n\tBusy = 'busy',\n}\n\n\
		 export const READY_STATE = 'ready';\n",
	);

	Scratch.Write("vs/product/broken.ts", "export const = ;\n");
}

/// Serialize every table of an outcome (not `Stats`) for byte comparison.
pub fn Snapshot(Outcome: &Outcome::ScanOutcomeRow) -> String {

	serde_json::to_string(&serde_json::json!({
		"Channels": &Outcome.Channels,
		"Commands": &Outcome.Commands,
		"Conditions": &Outcome.Conditions,
		"Constants": &Outcome.Constants,
		"Consumers": &Outcome.Consumers,
		"Events": &Outcome.Events,
		"ExtensionPoints": &Outcome.ExtensionPoints,
		"Keybindings": &Outcome.Keybindings,
		"Matched": &Outcome.Matched,
		"Menus": &Outcome.Menus,
		"Mined": &Outcome.Mined,
		"PromptLocations": &Outcome.PromptLocations,
		"Proxies": &Outcome.Proxies,
		"Scanned": Outcome.Scanned,
		"Schemas": &Outcome.Schemas,
		"Services": &Outcome.Services,
		"Skipped": Outcome.Skipped,
		"StateFamilies": &Outcome.StateFamilies,
		"Surfaces": &Outcome.Surfaces,
	}))
	.expect("snapshot serializes")
}

/// Every file below `Dir`, recursively.
pub fn Files(Dir: &Path) -> Vec<PathBuf> {

	let mut Out: Vec<PathBuf> = Vec::new();

	Visit(Dir, &mut Out);

	Out
}

fn Visit(Dir: &Path, Out: &mut Vec<PathBuf>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Visit(&Path, Out);
		} else {
			Out.push(Path);
		}
	}
}

/// Number of records in the scratch tree's typed redb cache.
pub fn Record_Count(Scratch: &Scratch) -> usize {

	let Config = Scratch.Config(true);

	Store::Cache::FactScan::Shard::All::Fn()
		.into_iter()
		.map(|Shard| {
			let Shard_Config = Store::Cache::FactScan::Shard::Configuration::Fn(
				&Config, Shard,
			);

			Store::Cache::FactScan::Count::Fn(&Shard_Config)
				.expect("count shard records")
		})
		.sum()
}

/// The configuration view of the shard that holds `Relative`.
pub fn Shard_Config(
	Scratch: &Scratch,

	Relative: &str,
) -> Hosted::FactScan::Configuration::FactScanConfigurationRow {

	let Config = Scratch.Config(true);

	Store::Cache::FactScan::Shard::Configuration::Fn(
		&Config,

		Store::Cache::FactScan::Shard::Of::Relative(Relative),
	)
}

/// The configuration view of one named shard.
pub fn Shard_Configuration(
	Scratch: &Scratch,

	Shard: Store::Cache::FactScan::Shard::FactScanShard,
) -> Hosted::FactScan::Configuration::FactScanConfigurationRow {

	let Config = Scratch.Config(true);

	Store::Cache::FactScan::Shard::Configuration::Fn(&Config, Shard)
}

/// Number of records in one shard database of the scratch cache.
pub fn Shard_Count(
	Scratch: &Scratch,

	Shard: Store::Cache::FactScan::Shard::FactScanShard,
) -> usize {

	let Config = Shard_Configuration(Scratch, Shard);

	Store::Cache::FactScan::Count::Fn(&Config).expect("count shard records")
}

/// Stored record bytes (without the write timestamp) of one record in its
/// `Relative` shard, if present.
pub fn Read_Raw(
	Scratch: &Scratch,

	Relative: &str,

	Key: &str,
) -> Option<Vec<u8>> {

	let Config = Shard_Config(Scratch, Relative);

	Store::Cache::FactScan::Read_Raw::Fn(&Config, Key)
}

/// The path-keyed index key of `Relative` under the test configuration.
pub fn Index_Key(Scratch: &Scratch, Relative: &str) -> String {

	Cache::Key::Index::Fn(&Scratch.Config(true).Version, Relative)
}

/// The indexed-path manifest key under the test configuration.
pub fn Manifest_Key(Scratch: &Scratch) -> String {

	Cache::Key::Index_Manifest::Fn(&Scratch.Config(true).Version)
}

/// Read the index entry and content hash of `Relative` from the scratch cache.
pub fn Read_Index(
	Scratch: &Scratch,

	Relative: &str,
) -> Option<(Cache::Index::Entry, String)> {

	let Session = Open_Session(Scratch);

	let Key = Index_Key(Scratch, Relative);

	Cache::Store::Read::Fn(&Session, Relative, &Key).and_then(|Record| {
		Cache::Record::Into_Index(
			Record,

			&Key,

			&Scratch.Config(true).Version,

			Relative,
		)
	})
}

/// Read the manifest paths from the scratch cache, or `None` when absent or
/// corrupt.
pub fn Manifest_Paths(Scratch: &Scratch) -> Option<Vec<String>> {

	let Session = Open_Session(Scratch);

	let Key = Manifest_Key(Scratch);

	Cache::Store::Read::Fn(&Session, "", &Key).and_then(|Record| {
		Cache::Record::Into_Index_Manifest(
			Record,

			&Key,

			&Scratch.Config(true).Version,
		)
	})
}

/// Number of `.json` or `.tmp` files below the cache directory; must stay `0`
/// (no JSON intermediate and no temporary record file).
pub fn Artifact_Count(Scratch: &Scratch) -> usize {

	Files(&Scratch.Cache)
		.iter()
		.filter(|Each| {
			matches!(
				Each.extension().and_then(|Extension| Extension.to_str()),

				Some("json") | Some("tmp")
			)
		})
		.count()
}

/// Open the scratch cache session with the test configuration.
pub fn Open_Session(
	Scratch: &Scratch,
) -> Store::Cache::FactScan::Shard::Session::ShardSessionRow {

	Store::Cache::FactScan::Shard::Session::Open(&Scratch.Config(true))
		.expect("open sharded cache")
}

/// The content-addressed key of the cached record for `Relative` of the given
/// payload kind (`Symbols` or `Contribution`).
pub fn Find_Key(Scratch: &Scratch, Relative: &str, Symbols: bool) -> String {

	let Config = Scratch.Config(true);

	for Shard in Store::Cache::FactScan::Shard::All::Fn() {
		let Shard_Config =
			Store::Cache::FactScan::Shard::Configuration::Fn(&Config, Shard);

		let Ok(Keys) = Store::Cache::FactScan::Keys::Fn(&Shard_Config) else {
			continue;
		};

		for Key in Keys {
			let Some(Envelope) =
				Store::Cache::FactScan::Read::Fn(&Shard_Config, &Key)

			else {
				continue;
			};

			if Envelope.Relative != Relative {
				continue;
			}

			let Some(Data) = Cache::Record::Codec::Decode(&Envelope.Payload)

			else {
				continue;
			};

			let Matches = if Symbols {
				matches!(Data, Cache::Record::Data::Symbols { .. })
			} else {
				matches!(Data, Cache::Record::Data::Contribution(_))
			};

			if Matches {
				return Key;
			}
		}
	}

	panic!("no cache record for {Relative} (symbols={Symbols})");
}

/// The kinds and merged enum/const digests carried by the current `a.ts`
/// contribution record, for standalone garbage-collection reference tests.
pub fn Digests(Scratch: &Scratch) -> (String, String) {

	let Key = Find_Key(Scratch, "vs/product/a.ts", false);

	let Config = Shard_Config(Scratch, "vs/product/a.ts");

	let Record = Store::Cache::FactScan::Read::Fn(&Config, &Key)
		.expect("a.ts contribution record");

	(Record.Kinds_SHA256, Record.Enums_SHA256)
}
