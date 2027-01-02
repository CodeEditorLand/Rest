//! # Test::FactScanCache::CorruptionAndPruning: corrupt records miss and pruning bounds the cache
//!
//! ## Contract
//!
//! - A corrupt contribution record is a miss: the file is recomputed, the
//!   record is healed, and the outcome equals the uncached baseline.
//! - A record for another file written under a key is rejected by identity: the
//!   file is recomputed and the outcome is unchanged.
//! - A corrupt symbol record is recomputed in the symbol pre-pass; the rebuilt
//!   table has the same digest, so contributions stay hits.
//! - A foreign file in the cache directory is ignored by the scan.
//! - Pruning to a tiny budget removes every record; the next run recomputes all
//!   files and still produces the baseline.
//! - The post-scan prune enforces the budget automatically.
//! - Pruning and clearing reclaim freed cache database pages by compacting the
//!   file after the scan session is dropped; compaction never counts a cache
//!   error.
//! - The post-scan compact trigger skips a warm scan inside redb's steady-state
//!   file envelope (above the budget but at most twice the budget) and still
//!   compacts a legacy-bloated file above twice the budget even when the prune
//!   removed nothing; the scheduler reports that compaction through
//!   `Cache::Store::Report` with reason `compacted` and reclaimed bytes.
//! - The cache directory holds only the Store-owned redb database; no JSON or
//!   temporary record file is written.

use LibraryRest::Fact::{Analysis::Kinds::Defaults, Scan::Cache};

use super::Support::{
	Artifact_Count,
	FILES,
	Find_Key,
	Open_Session,
	Populate,
	RECORDS,
	Read_Raw,
	Record_Count,
	SYMBOL_FILES,
	Scratch,
	Snapshot,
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

	assert_eq!(Record_Count(&Scratch), RECORDS);

	assert_eq!(
		Artifact_Count(&Scratch),
		0,
		"only the typed redb cache database is written"
	);

	// 1. Corrupt contribution record: a miss that is recomputed and healed.
	let Contribution_Key = Find_Key(&Scratch, "vs/product/c.ts", false);

	{
		let Session = Open_Session(&Scratch);

		assert_eq!(
			Session.Write_Raw("vs/product/c.ts", &Contribution_Key, b"corrupt"),
			Ok(true)
		);
	}

	let Healed = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Healed.Stats.Cached, FILES - 1);

	assert_eq!(Healed.Stats.Parsed, 1);

	assert_eq!(Healed.Stats.Cache_Writes, 1, "the corrupt record is rewritten");

	assert_eq!(Healed.Stats.Index_Hits, FILES - 1);

	assert_eq!(Healed.Stats.Index_Misses, 1);

	assert_eq!(Healed.Stats.Index_Updates, 0);

	assert_eq!(Healed.Stats.Manifest_Writes, 0);

	assert_eq!(Healed.Stats.Cache_Errors, 0);

	assert_eq!(Snapshot(&Healed), Baseline);

	assert_eq!(Artifact_Count(&Scratch), 0);

	// The healed record is reused on the next warm run.
	let Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Warm.Stats.Cached, FILES);

	assert_eq!(Warm.Stats.Parsed, 0);

	// 2. A record for another file written under c.ts's key: rejected by
	// identity, c.ts recomputed, outcome unchanged.
	let Other_Key = Find_Key(&Scratch, "vs/product/d.ts", false);

	let Other_Bytes = Read_Raw(&Scratch, "vs/product/d.ts", &Other_Key)
		.expect("d.ts contribution record exists");

	{
		let Session = Open_Session(&Scratch);

		assert_eq!(
			Session.Write_Raw(
				"vs/product/c.ts",
				&Contribution_Key,
				&Other_Bytes
			),
			Ok(true)
		);
	}

	let Swapped = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Swapped.Stats.Cached, FILES - 1);

	assert_eq!(Swapped.Stats.Parsed, 1);

	assert_eq!(Snapshot(&Swapped), Baseline);

	// 3. Corrupt symbol record: the symbol pre-pass recomputes that file;
	// the rebuilt table is identical (same digest), so contributions stay hits.
	let Symbol_Key = Find_Key(&Scratch, "vs/product/a.ts", true);

	{
		let Session = Open_Session(&Scratch);

		assert_eq!(
			Session.Write_Raw("vs/product/a.ts", &Symbol_Key, b"not a record"),
			Ok(true)
		);
	}

	let Symbol_Healed = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Symbol_Healed.Stats.Symbols_Cached, SYMBOL_FILES - 1);

	assert_eq!(Symbol_Healed.Stats.Symbols_Parsed, 1);

	assert_eq!(Symbol_Healed.Stats.Index_Hits, FILES - 1);

	assert_eq!(Symbol_Healed.Stats.Index_Misses, 1);

	assert_eq!(Symbol_Healed.Stats.Cached, FILES);

	assert_eq!(Symbol_Healed.Stats.Parsed, 0);

	assert_eq!(Snapshot(&Symbol_Healed), Baseline);

	// 4. A foreign temporary file in the cache directory is ignored by the
	// scan and untouched by the Store-owned prune/clear.
	let Foreign =
		Scratch.Cache.join("records").join("zz").join("abandoned.tmp");

	std::fs::create_dir_all(Foreign.parent().expect("foreign parent"))
		.expect("create foreign directory");

	std::fs::write(&Foreign, b"partial garbage").expect("write foreign file");

	let With_Foreign = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&With_Foreign), Baseline);

	std::fs::remove_file(&Foreign).expect("remove foreign file");

	// 5. Prune to a tiny budget removes every record; the next run recomputes
	// all files and still produces the baseline.
	let mut Budget = Enabled.clone();

	Budget.Max_Bytes = 1;

	assert_eq!(
		Cache::Store::Prune::Fn(
			&Budget,
			&Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000),
		)
		.expect("prune"),
		RECORDS
	);

	assert_eq!(Record_Count(&Scratch), 0);

	let After_Prune = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(After_Prune.Stats.Cached, 0);

	assert_eq!(After_Prune.Stats.Parsed, FILES);

	assert_eq!(After_Prune.Stats.Symbols_Parsed, SYMBOL_FILES);

	assert_eq!(After_Prune.Stats.Index_Hits, 0);

	assert_eq!(After_Prune.Stats.Index_Misses, FILES);

	assert_eq!(After_Prune.Stats.Index_Updates, FILES);

	assert_eq!(After_Prune.Stats.Manifest_Writes, 1);

	assert_eq!(Snapshot(&After_Prune), Baseline);

	// 6. The post-scan prune enforces the budget automatically.
	let mut Tiny = Enabled.clone();

	Tiny.Max_Bytes = 1;

	let Pruned_Run = Scratch.Run(&Kinds, &Tiny);

	assert_eq!(Pruned_Run.Stats.Pruned, RECORDS);

	assert_eq!(Record_Count(&Scratch), 0);

	assert_eq!(Snapshot(&Pruned_Run), Baseline);

	assert_eq!(Pruned_Run.Stats.Cache_Errors, 0);

	// 7. The post-scan prune compacts the cache database after removing
	// records: a large raw record forces the file to grow, and the next pruned
	// scan reclaims the freed pages.
	let Database = Store::Cache::FactScan::Shard::Path::Fn(
		&Enabled,
		Store::Cache::FactScan::Shard::FactScanShard::Other,
	);

	{
		let Session = Open_Session(&Scratch);

		assert_eq!(
			Session.Write_Raw("", "oversized", &vec![b'x'; 2 * 1024 * 1024]),
			Ok(true)
		);
	}

	let Bloated =
		std::fs::metadata(&Database).expect("cache database exists").len();

	assert!(
		Bloated >= 2 * 1024 * 1024,
		"bloated cache database is {Bloated} bytes"
	);

	let Compacted_Run = Scratch.Run(&Kinds, &Tiny);

	assert_eq!(Compacted_Run.Stats.Cache_Errors, 0);

	assert_eq!(Record_Count(&Scratch), 0);

	let Compacted =
		std::fs::metadata(&Database).expect("cache database exists").len();

	assert!(
		Compacted < Bloated / 2,
		"compacted cache database is {Compacted} bytes, bloated {Bloated}"
	);

	assert_eq!(Snapshot(&Compacted_Run), Baseline);

	// 8. The post-scan compact trigger: a warm scan inside redb's steady-state
	// envelope (file larger than the budget but at most twice the budget) does
	// not compact; a legacy-bloated file above twice the budget still compacts
	// even when the prune removed nothing.
	const Bloat_Payload: usize = 64 * 1024;

	const Bloat_Records: usize = 32;

	const Bloat_Kept: usize = 8;

	let Bloat_Bytes =
		(Bloat_Payload - Store::Cache::FactScan::Record::Header_Bytes) as u64;

	{
		let Session = Open_Session(&Scratch);

		for Index in 0..Bloat_Records {
			assert_eq!(
				Session.Write_Raw(
					"",
					&format!("bloat-{Index:02}"),
					&vec![b'x'; Bloat_Payload],
				),
				Ok(true)
			);
		}

		assert_eq!(Session.Flush(), Ok(Bloat_Records));

		// Prune to the kept records through the session: freed pages stay in
		// the file because only the stateless leaf compacts.
		let Clock = Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000);

		assert_eq!(
			Session.Prune(Bloat_Kept as u64 * Bloat_Bytes, &Clock),
			Ok(Bloat_Records - Bloat_Kept)
		);
	}

	let Bloated_Steady =
		std::fs::metadata(&Database).expect("cache database exists").len();

	assert!(
		Bloated_Steady >= 2 * 1024 * 1024,
		"bloated steady database is {Bloated_Steady} bytes"
	);

	let Kept_Bytes = Bloat_Kept as u64 * Bloat_Bytes;

	// Between the budget and twice the budget: the warm scan must not compact.
	let Steady_Budget = Bloated_Steady / 2 + Bloated_Steady / 4;

	assert!(
		Steady_Budget > Kept_Bytes + 64 * 1024
			&& Steady_Budget < Bloated_Steady
			&& Bloated_Steady <= 2 * Steady_Budget,
		"steady budget {Steady_Budget}, file {Bloated_Steady}, kept {Kept_Bytes}"
	);

	let mut Steady = Enabled.clone();

	Steady.Max_Bytes = Steady_Budget;

	let _ = Scratch.Run(&Kinds, &Steady);

	let Warm_Steady = Scratch.Run(&Kinds, &Steady);

	assert_eq!(Warm_Steady.Stats.Cached, FILES);

	assert_eq!(Warm_Steady.Stats.Parsed, 0);

	assert_eq!(Warm_Steady.Stats.Pruned, 0);

	assert_eq!(Warm_Steady.Stats.Index_Hits, FILES);

	assert_eq!(Warm_Steady.Stats.Index_Misses, 0);

	assert_eq!(Warm_Steady.Stats.Index_Updates, 0);

	assert_eq!(Warm_Steady.Stats.Manifest_Writes, 0);

	assert_eq!(Warm_Steady.Stats.Cache_Errors, 0);

	let After_Steady =
		std::fs::metadata(&Database).expect("cache database exists").len();

	assert!(
		After_Steady >= Bloated_Steady,
		"a warm scan inside the steady envelope compacted: {After_Steady} < {Bloated_Steady}"
	);

	// Above twice the budget: the legacy-bloat fallback still compacts even
	// though the prune removed nothing.
	let Legacy_Budget = After_Steady / 2 - 1;

	assert!(
		Legacy_Budget > Kept_Bytes + 64 * 1024
			&& After_Steady > 2 * Legacy_Budget,
		"legacy budget {Legacy_Budget}, file {After_Steady}, kept {Kept_Bytes}"
	);

	let mut Legacy = Enabled.clone();

	Legacy.Max_Bytes = Legacy_Budget;

	let Legacy_Run = Scratch.Run(&Kinds, &Legacy);

	assert_eq!(Legacy_Run.Stats.Pruned, 0);

	assert_eq!(Legacy_Run.Stats.Cache_Errors, 0);

	let Report = Cache::Store::Report::Fn(
		&Legacy,
		Store::Cache::FactScan::Shard::FactScanShard::Other,
	)
	.expect("the scheduler evaluated the cache database");

	assert!(Report.Compacted);

	assert_eq!(
		Report.Reason,
		::Store::Derived::Compact::Decision::Reason::Compacted
	);

	assert!(Report.Reclaimed_Bytes > 0);

	let After_Legacy =
		std::fs::metadata(&Database).expect("cache database exists").len();

	assert!(
		After_Legacy < After_Steady * 3 / 4,
		"legacy bloat was not compacted: {After_Legacy} bytes, was {After_Steady}"
	);

	assert_eq!(Snapshot(&Legacy_Run), Baseline);
}
