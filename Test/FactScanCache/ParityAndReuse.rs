//! # Test::FactScanCache::ParityAndReuse: cold/warm/disabled parity and counts
//!
//! ## Contract
//!
//! - Cache disabled: the outcome is the uncached baseline, no cache directory
//!   is created, and every file goes through the collector.
//! - Cold enabled run: every file is collected, every symbol-bearing file is
//!   parsed, `FILES + SYMBOL_FILES` contribution/symbol records plus one index
//!   entry per file and one manifest are written with no temporary left behind,
//!   and the outcome equals the uncached baseline byte for byte.
//! - Warm enabled run: every contribution and symbol record is reused (`Parsed
//!   == 0`, `Symbols_Parsed == 0`), no file text is read, no record is
//!   rewritten, and the outcome still equals the baseline.

use LibraryRest::Fact::Analysis::Kinds::Defaults;

use super::Support::{
	Artifact_Count,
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

	let Scratch = Scratch::New("parity");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Enabled = Scratch.Config(true);

	// Cache disabled: the baseline outcome and no cache directory.
	let Baseline_Outcome = Scratch.Run(&Kinds, &Disabled);

	assert!(!Baseline_Outcome.Stats.Cache_Enabled);

	assert_eq!(Baseline_Outcome.Stats.Cached, 0);

	assert_eq!(Baseline_Outcome.Stats.Parsed, FILES);

	assert_eq!(Baseline_Outcome.Stats.Symbols_Cached, 0);

	assert_eq!(Baseline_Outcome.Stats.Symbols_Parsed, SYMBOL_FILES);

	assert_eq!(Baseline_Outcome.Stats.Scanned, SCANNED);

	assert_eq!(Baseline_Outcome.Stats.Skipped, FILES - SCANNED);

	assert_eq!(Baseline_Outcome.Stats.Files, FILES);

	assert!(Baseline_Outcome.Stats.Bytes_Read > 0);

	assert!(!Scratch.Cache.exists(), "a disabled cache writes nothing");

	assert!(
		!Baseline_Outcome.Commands.is_empty(),

		"the fixture exercises the command collector"
	);

	let Baseline = Snapshot(&Baseline_Outcome);

	// Cold enabled run: every file is collected and the outcome is identical.
	let Cold_Outcome = Scratch.Run(&Kinds, &Enabled);

	assert!(Cold_Outcome.Stats.Cache_Enabled);

	assert_eq!(Cold_Outcome.Stats.Cached, 0);

	assert_eq!(Cold_Outcome.Stats.Parsed, FILES);

	assert_eq!(Cold_Outcome.Stats.Symbols_Cached, 0);

	assert_eq!(Cold_Outcome.Stats.Symbols_Parsed, SYMBOL_FILES);

	assert_eq!(Cold_Outcome.Stats.Cache_Errors, 0);

	assert_eq!(Cold_Outcome.Stats.Cache_Writes, FILES + SYMBOL_FILES);

	assert_eq!(Cold_Outcome.Stats.Index_Updates, FILES);

	assert_eq!(Cold_Outcome.Stats.Manifest_Writes, 1);

	assert_eq!(Cold_Outcome.Stats.Index_Hits, 0);

	assert_eq!(Cold_Outcome.Stats.Index_Misses, FILES);

	assert_eq!(
		Cold_Outcome.Stats.Bytes_Read,

		Baseline_Outcome.Stats.Bytes_Read
	);

	assert_eq!(
		Snapshot(&Cold_Outcome),

		Baseline,

		"cold cache output equals uncached output"
	);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	assert_eq!(
		Artifact_Count(&Scratch),

		0,

		"no JSON or temporary record file is left behind"
	);

	// Warm run: every record is reused and the outcome stays byte-identical.
	let Warm_Outcome = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Warm_Outcome.Stats.Cached, FILES);

	assert_eq!(Warm_Outcome.Stats.Parsed, 0);

	assert_eq!(Warm_Outcome.Stats.Symbols_Cached, SYMBOL_FILES);

	assert_eq!(Warm_Outcome.Stats.Symbols_Parsed, 0);

	assert_eq!(Warm_Outcome.Stats.Cache_Writes, 0);

	assert_eq!(Warm_Outcome.Stats.Bytes_Read, 0);

	assert_eq!(Warm_Outcome.Stats.Index_Hits, FILES);

	assert_eq!(Warm_Outcome.Stats.Index_Misses, 0);

	assert_eq!(Warm_Outcome.Stats.Index_Updates, 0);

	assert_eq!(Warm_Outcome.Stats.Manifest_Writes, 0);

	assert_eq!(Warm_Outcome.Stats.Cache_Errors, 0);

	assert_eq!(
		Warm_Outcome.Stats.Bytes_Cached, Cold_Outcome.Stats.Bytes_Read,

		"warm cache serves every file's bytes from the index"
	);

	assert_eq!(
		Snapshot(&Warm_Outcome),

		Baseline,

		"warm cache output equals uncached output"
	);

	assert_eq!(Warm_Outcome.Stats.Scanned, SCANNED);

	assert_eq!(Warm_Outcome.Stats.Skipped, FILES - SCANNED);
}
