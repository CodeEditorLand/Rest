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
pub const FILES:usize = 5;

/// Valid modules written by `Populate` (the rest is the skipped module).
pub const SCANNED:usize = 4;

/// Modules the symbol pre-pass parses: the two `enum ` declaration files plus
/// `b.ts`, which contains `const ` and a quoted import.
pub const SYMBOL_FILES:usize = 3;

/// One isolated scratch tree.
pub struct Scratch {
	pub Root:PathBuf,

	pub Src:PathBuf,

	pub Cache:PathBuf,
}

impl Scratch {
	/// Create an empty scratch tree.
	pub fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir().join(format!(
			"land-fact-scan-cache-{Name}-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		let Src = Root.join("src");

		std::fs::create_dir_all(&Src).expect("create scratch src");

		let Cache = Root.join("cache");

		Scratch { Root, Src, Cache }
	}

	/// Write one candidate module under `src/`.
	pub fn Write(&self, Relative:&str, Text:&str) {
		let At = self.Src.join(Relative);

		std::fs::create_dir_all(At.parent().expect("module parent"))
			.expect("create module directory");

		std::fs::write(&At, Text).expect("write module");
	}

	/// The scan layout pointing at this scratch tree.
	pub fn Layout(&self) -> LibraryRest::Layout::Struct {
		LibraryRest::Layout::Struct {
			Dependency:{
				let Eliminated:&'static str = Box::leak(
					self.Root.to_string_lossy().into_owned().into_boxed_str(),
				);

				Eliminated
			},

			Target:"",

			Source:{
				let Eliminated:&'static str =
					Box::leak(String::from("src").into_boxed_str());

				Eliminated
			},

			Out:"",

			Extension:"",
		}
	}

	/// The test cache configuration: explicit directory and version, pruning
	/// disabled, global pool.
	pub fn Config(
		&self,

		Enabled:bool,
	) -> Hosted::FactScan::Configuration::Struct {
		Hosted::FactScan::Configuration::Struct {
			Enabled,

			Directory:self.Cache.clone(),

			Max_Bytes:0,

			Batch_Records:
				Hosted::FactScan::Configuration::Default_Batch_Records,

			Batch_Bytes:Hosted::FactScan::Configuration::Default_Batch_Bytes,

			Version:String::from("fact-scan-test/1"),

			Threads:0,
		}
	}

	/// Run the scan with `Kinds` and `Config`.
	pub fn Run(
		&self,

		Kinds:&[Store::Knowledge::FactKind::Type],

		Config:&Hosted::FactScan::Configuration::Struct,
	) -> Outcome::Struct {
		let Layout = self.Layout();

		Run::With::Configured(&Layout, Kinds, Config).expect("scan succeeds")
	}

	/// Run the scan with the default kinds and return the outcome snapshot.
	pub fn Snapshot(
		&self,

		Config:&Hosted::FactScan::Configuration::Struct,
	) -> String {
		let Kinds = Defaults::Fn();

		Snapshot(&self.Run(&Kinds, Config))
	}
}

impl Drop for Scratch {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// Write the standard five-module fixture tree.
pub fn Populate(Scratch:&Scratch) {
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
pub fn Snapshot(Outcome:&Outcome::Struct) -> String {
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
pub fn Files(Dir:&Path) -> Vec<PathBuf> {
	let mut Out:Vec<PathBuf> = Vec::new();

	Visit(Dir, &mut Out);

	Out
}

fn Visit(Dir:&Path, Out:&mut Vec<PathBuf>) {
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
pub fn Record_Count(Scratch:&Scratch) -> usize {
	Store::Cache::FactScan::Count::Fn(&Scratch.Config(true))
		.expect("count cache records")
}

/// Number of `.json` or `.tmp` files below the cache directory; must stay `0`
/// (no JSON intermediate and no temporary record file).
pub fn Artifact_Count(Scratch:&Scratch) -> usize {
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
	Scratch:&Scratch,
) -> Store::Cache::FactScan::Session::Struct {
	Store::Cache::FactScan::Session::Open(&Scratch.Config(true))
		.expect("open cache database")
}

/// The content-addressed key of the cached record for `Relative` of the given
/// payload kind (`Symbols` or `Contribution`).
pub fn Find_Key(Scratch:&Scratch, Relative:&str, Symbols:bool) -> String {
	let Session = Open_Session(Scratch);

	for Key in Session.Keys().expect("list cache keys") {
		let Some(Record) = Cache::Store::Read::Fn(&Session, &Key) else {
			continue;
		};

		if Record.Relative != Relative {
			continue;
		}

		let Is_Symbols =
			matches!(Record.Data, Cache::Record::Data::Symbols { .. });

		if Is_Symbols == Symbols {
			return Key;
		}
	}

	panic!("no cache record for {Relative} (symbols={Symbols})");
}
