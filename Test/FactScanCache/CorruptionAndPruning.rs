//! # Test::FactScanCache::CorruptionAndPruning: corrupt records miss, prune
//! bounds the cache
//!
//! ## Contract
//!
//! - A truncated contribution record is a miss: the file is recomputed, the
//!   record is healed, and the outcome equals the uncached baseline.
//! - A record for another file copied over a record is rejected by identity:
//!   the file is recomputed and the outcome is unchanged.
//! - A truncated symbol record is recomputed in the symbol pre-pass; the
//!   rebuilt table has the same digest, so contributions stay hits.
//! - An abandoned `*.tmp` file is ignored by the scan.
//! - Pruning to a tiny budget removes every record; the next run recomputes all
//!   files and still produces the baseline.
//! - The post-scan prune enforces the budget automatically.

use LibraryRest::Fact::{Analysis::Kinds::Defaults, Scan::Cache};

use super::Support::{
	FILES,
	Populate,
	Record_Containing,
	Record_Count,
	SYMBOL_FILES,
	Scratch,
	Snapshot,
	Temp_Count,
};

#[test]
pub fn Fn() {

	let Scratch = Scratch::New("corruption");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Enabled = Scratch.Config(true);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Cold = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Cold), Baseline);

	assert_eq!(Record_Count(&Scratch), FILES + SYMBOL_FILES);

	// 1. Truncated contribution record: a miss that is recomputed and healed.
	let Record = Record_Containing(
		&Scratch,

		&["\"Relative\":\"vs/product/c.ts\"", "\"Kind\":\"Contribution\""],
	)
	.expect("c.ts contribution record exists");

	std::fs::write(&Record, b"{\"Schema\":").expect("truncate record");

	let Healed = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Healed.Stats.Cached, FILES - 1);

	assert_eq!(Healed.Stats.Parsed, 1);

	assert_eq!(Healed.Stats.Cache_Writes, 1, "the corrupt record is rewritten");

	assert_eq!(Healed.Stats.Cache_Errors, 0);

	assert_eq!(Snapshot(&Healed), Baseline);

	assert_eq!(Temp_Count(&Scratch), 0);

	// The healed record is reused on the next warm run.
	let Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Warm.Stats.Cached, FILES);

	assert_eq!(Warm.Stats.Parsed, 0);

	// 2. A record for another file copied over c.ts's record: rejected by
	// identity, c.ts recomputed, outcome unchanged.
	let Other = Record_Containing(
		&Scratch,

		&["\"Relative\":\"vs/product/d.ts\"", "\"Kind\":\"Contribution\""],
	)
	.expect("d.ts contribution record exists");

	let Other_Bytes = std::fs::read(&Other).expect("read d.ts record");

	std::fs::write(&Record, &Other_Bytes).expect("overwrite c.ts record");

	let Swapped = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Swapped.Stats.Cached, FILES - 1);

	assert_eq!(Swapped.Stats.Parsed, 1);

	assert_eq!(Snapshot(&Swapped), Baseline);

	// 3. Truncated symbol record: the symbol pre-pass recomputes that file;
	// the rebuilt table is identical (same digest), so contributions stay hits.
	let Symbol = Record_Containing(
		&Scratch,

		&["\"Relative\":\"vs/product/a.ts\"", "\"Kind\":\"Symbols\""],
	)
	.expect("a.ts symbol record exists");

	std::fs::write(&Symbol, b"not json").expect("corrupt symbol record");

	let Symbol_Healed = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Symbol_Healed.Stats.Symbols_Cached, SYMBOL_FILES - 1);

	assert_eq!(Symbol_Healed.Stats.Symbols_Parsed, 1);

	assert_eq!(Symbol_Healed.Stats.Cached, FILES);

	assert_eq!(Symbol_Healed.Stats.Parsed, 0);

	assert_eq!(Snapshot(&Symbol_Healed), Baseline);

	// 4. An abandoned temporary file is ignored by the scan.
	let Temp = Scratch.Cache.join("records").join("zz").join("abandoned.tmp");

	std::fs::create_dir_all(Temp.parent().expect("temp parent"))
		.expect("create temp shard");

	std::fs::write(&Temp, b"partial garbage").expect("write abandoned temp");

	let With_Temp = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&With_Temp), Baseline);

	// 5. Prune to a tiny budget removes every record; the next run recomputes
	// all files and still produces the baseline.
	let mut Budget = Enabled.clone();

	Budget.Max_Bytes = 1;

	let Removed = Cache::Store::Prune::Fn(
		&Budget,

		&Hosted::Time::Manual_Clock::New(1_700_000_000_000),
	)
	.expect("prune");

	assert_eq!(Removed, FILES + SYMBOL_FILES);

	assert_eq!(Record_Count(&Scratch), 0);

	assert!(Temp.exists(), "a fresh temporary file is not pruned");

	let After_Prune = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(After_Prune.Stats.Cached, 0);

	assert_eq!(After_Prune.Stats.Parsed, FILES);

	assert_eq!(After_Prune.Stats.Symbols_Parsed, SYMBOL_FILES);

	assert_eq!(Snapshot(&After_Prune), Baseline);

	// 6. The post-scan prune enforces the budget automatically.
	let mut Tiny = Enabled.clone();

	Tiny.Max_Bytes = 1;

	let Pruned_Run = Scratch.Run(&Kinds, &Tiny);

	assert_eq!(Pruned_Run.Stats.Pruned, FILES + SYMBOL_FILES);

	assert_eq!(Record_Count(&Scratch), 0);

	assert_eq!(Snapshot(&Pruned_Run), Baseline);
}
