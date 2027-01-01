//! # Test::FactScanCache::Invalidation: content, kinds and version invalidation
//!
//! ## Contract
//!
//! - Editing a plain module re-collects only that file and the outcome equals
//!   the uncached run on the edited tree.
//! - Editing an `enum` value changes the enum-table digest: only the edited
//!   file's symbol record is reparsed, every contribution is re-collected, and
//!   the outcome equals the uncached run.
//! - Adding a promoted fact kind changes the kinds digest: every contribution
//!   misses while symbol records stay hits.
//! - Changing the collector version invalidates symbol and contribution records
//!   alike, writing new records beside the old ones; with pruning enabled the
//!   bounded prune evicts the old generation before its byte budget.
//! - Removing a candidate file removes it from the walk; the outcome equals the
//!   uncached run on the reduced tree.
//! - Rewriting every candidate with identical content (a new modification time,
//!   like a rebuilt checkout or binary stamp change) reuses every record: the
//!   cache is keyed by content digest and the semantic version, never file or
//!   executable metadata.

use LibraryRest::Fact::Analysis::Kinds::Defaults;

use super::Support::{
	FILES,
	Populate,
	RECORDS,
	Record_Count,
	SCANNED,
	SYMBOL_FILES,
	Scratch,
	Snapshot,
};

#[test]
pub fn Fn() {

	let Scratch = Scratch::New("invalidation");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Enabled = Scratch.Config(true);

	// Populate the cache.
	let _ = Scratch.Run(&Kinds, &Enabled);

	// 1. Edit a plain module (no enum/const): only that file is re-collected.
	Scratch.Write(
		"vs/product/c.ts",

		"export function plain():number {\n\treturn 2;\n}\n",
	);

	let Edited = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Edited.Stats.Cached, FILES - 1);

	assert_eq!(Edited.Stats.Parsed, 1);

	assert_eq!(Edited.Stats.Symbols_Cached, SYMBOL_FILES);

	assert_eq!(Edited.Stats.Symbols_Parsed, 0);

	assert_eq!(Edited.Stats.Cache_Writes, 1);

	assert_eq!(Edited.Stats.Index_Updates, 1);

	assert_eq!(Edited.Stats.Index_Misses, 1);

	assert_eq!(Edited.Stats.Index_Hits, FILES - 1);

	assert_eq!(
		Snapshot(&Edited),

		Snapshot(&Scratch.Run(&Kinds, &Disabled)),

		"the edited outcome equals the uncached run"
	);

	let Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Warm.Stats.Cached, FILES);

	assert_eq!(Warm.Stats.Parsed, 0);

	assert_eq!(Warm.Stats.Index_Hits, FILES);

	assert_eq!(Warm.Stats.Index_Misses, 0);

	assert_eq!(Warm.Stats.Index_Updates, 0);

	assert_eq!(Warm.Stats.Manifest_Writes, 0);

	// 2. Edit an enum value: the table digest changes, so every contribution
	// is re-collected while only the edited file's symbol record is reparsed.
	Scratch.Write(
		"vs/product/a.ts",

		"export const enum ChannelIDs {\n\tTerminal = 'terminal-v2',\n\tLog = \
		 'log',\n}\n\nexport const TERMINAL_CHANNEL_NAME = 'terminal';\n\n\
		 export function activate():void {\n\tregisterCommand('sample.command', \
		 () => {});\n\tregisterChannel('terminal');\n}\n",
	);

	let Enum_Edited = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Enum_Edited.Stats.Symbols_Parsed, 1);

	assert_eq!(Enum_Edited.Stats.Symbols_Cached, SYMBOL_FILES - 1);

	assert_eq!(
		Enum_Edited.Stats.Cached, 0,

		"an enum-table change invalidates every contribution"
	);

	assert_eq!(Enum_Edited.Stats.Parsed, FILES);

	let Baseline_Edited = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	assert_eq!(Snapshot(&Enum_Edited), Baseline_Edited);

	let Warm_After_Enum = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Warm_After_Enum.Stats.Cached, FILES);

	assert_eq!(Warm_After_Enum.Stats.Symbols_Cached, SYMBOL_FILES);

	assert_eq!(Warm_After_Enum.Stats.Parsed, 0);

	// 3. Kinds change: the kinds digest changes, every contribution misses;
	// symbol records are unaffected.
	let mut Promoted = Defaults::Fn();

	let mut Extra = Promoted[0].clone();

	Extra.ID = String::from("Extra");

	Extra.Callee = String::from("sampleExtra");

	Promoted.push(Extra);

	let Kinds_Run = Scratch.Run(&Promoted, &Enabled);

	assert_eq!(Kinds_Run.Stats.Cached, 0);

	assert_eq!(Kinds_Run.Stats.Parsed, FILES);

	assert_eq!(Kinds_Run.Stats.Symbols_Cached, SYMBOL_FILES);

	assert_eq!(Kinds_Run.Stats.Symbols_Parsed, 0);

	assert_eq!(
		Snapshot(&Kinds_Run),

		Snapshot(&Scratch.Run(&Promoted, &Disabled))
	);

	// 4. Collector version change: every record (symbols and contributions)
	// misses and is written under new keys; old records remain untouched.
	let mut Other_Version = Enabled.clone();

	Other_Version.Version = String::from("fact-scan-test/2");

	let Records_Before = Record_Count(&Scratch);

	let Version_Run = Scratch.Run(&Kinds, &Other_Version);

	assert_eq!(Version_Run.Stats.Symbols_Parsed, SYMBOL_FILES);

	assert_eq!(Version_Run.Stats.Cached, 0);

	assert_eq!(Version_Run.Stats.Parsed, FILES);

	assert_eq!(Record_Count(&Scratch), Records_Before + RECORDS);

	assert_eq!(Snapshot(&Version_Run), Baseline_Edited);

	// 4b. With pruning enabled, the next scan evicts the old collector
	// generation before the byte budget: only the current generation remains
	// and its warm records stay hits.
	let mut Other_Version_Pruned = Other_Version.clone();

	Other_Version_Pruned.Max_Bytes = 64 * 1024 * 1024;

	let Evicted = Scratch.Run(&Kinds, &Other_Version_Pruned);

	assert_eq!(
		Evicted.Stats.Pruned, Records_Before,

		"every stale-generation record is evicted before the byte budget"
	);

	assert_eq!(Evicted.Stats.Cached, FILES);

	assert_eq!(Evicted.Stats.Parsed, 0);

	assert_eq!(Evicted.Stats.Symbols_Cached, SYMBOL_FILES);

	assert_eq!(Evicted.Stats.Symbols_Parsed, 0);

	assert_eq!(Evicted.Stats.Cache_Writes, 0);

	assert_eq!(Evicted.Stats.Index_Hits, FILES);

	assert_eq!(Evicted.Stats.Index_Misses, 0);

	assert_eq!(Evicted.Stats.Index_Updates, 0);

	assert_eq!(Evicted.Stats.Manifest_Writes, 0);

	assert_eq!(Evicted.Stats.Cache_Errors, 0);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	assert_eq!(Snapshot(&Evicted), Baseline_Edited);

	// 5. Removing a file: the walk no longer lists it; the outcome equals the
	// uncached run on the reduced tree.
	let _ = std::fs::remove_file(Scratch.Src.join("vs/product/broken.ts"));

	let Removed_Disabled = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Removed = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Removed), Removed_Disabled);

	assert_eq!(Removed.Stats.Skipped, 0);

	assert_eq!(Removed.Stats.Scanned, SCANNED);

	// 6. Negative control: rewriting every candidate with identical content (a
	// new modification time) keeps every record a hit; no executable or file
	// stamp is part of the key.
	for Relative in [
		"vs/product/a.ts",

		"vs/product/b.ts",

		"vs/product/c.ts",

		"vs/product/d.ts",
	] {
		let At = Scratch.Src.join(Relative);

		let Text = std::fs::read_to_string(&At).expect("read candidate");

		Scratch.Write(Relative, &Text);
	}

	let Touched = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Touched.Stats.Cached, SCANNED);

	assert_eq!(Touched.Stats.Parsed, 0);

	assert_eq!(Touched.Stats.Symbols_Cached, SYMBOL_FILES);

	assert_eq!(Touched.Stats.Symbols_Parsed, 0);

	assert_eq!(Touched.Stats.Cache_Writes, 0);

	assert_eq!(Touched.Stats.Index_Updates, SCANNED);

	assert_eq!(Touched.Stats.Index_Hits, 0);

	assert_eq!(Touched.Stats.Index_Misses, SCANNED);

	assert_eq!(Touched.Stats.Manifest_Writes, 0);

	assert_eq!(Touched.Stats.Cache_Errors, 0);

	assert_eq!(Snapshot(&Touched), Removed_Disabled);
}
