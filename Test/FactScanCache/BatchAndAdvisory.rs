//! # Test::FactScanCache::BatchAndAdvisory: bounded batch commits and the
//! read-only advisory fallback of the shared fact-scan cache
//!
//! ## Contract
//!
//! - A tiny record batch bound still produces the uncached baseline outcome,
//!   writes every record once on a cold scan and reuses every record warm.
//! - When another writer holds the cache database, a scan opens a read-only
//!   advisory session: warm records are reused, writes and prune are skipped,
//!   the writer fallback is counted once in `Cache_Errors` and
//!   `Cache_Read_Only` is set, and the outcome still equals the baseline.
//! - A cold scan while the writer is held persists nothing and produces the
//!   baseline outcome; once the writer is released the next scan is writable
//!   again.

use LibraryRest::Fact::Analysis::Kinds::Defaults;

use super::Support::{
	Artifact_Count,
	FILES,
	Open_Session,
	Populate,
	RECORDS,
	Record_Count,
	SYMBOL_FILES,
	Scratch,
	Snapshot,
};

#[test]
pub fn Batch_Commit() {

	let Scratch = Scratch::New("batch");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	// A record bound of two forces several commits during one cold scan; the
	// outcome and record count stay identical to the uncached baseline.
	let mut Batched = Scratch.Config(true);

	Batched.Batch_Records = 2;

	Batched.Batch_Bytes = 0;

	let Cold = Scratch.Run(&Kinds, &Batched);

	assert_eq!(Cold.Stats.Cache_Errors, 0);

	assert_eq!(Cold.Stats.Cache_Read_Only, false);

	assert_eq!(Cold.Stats.Cache_Writes, FILES + SYMBOL_FILES);

	assert_eq!(Cold.Stats.Cached, 0);

	assert_eq!(Cold.Stats.Parsed, FILES);

	assert_eq!(Cold.Stats.Symbols_Parsed, SYMBOL_FILES);

	assert_eq!(Cold.Stats.Index_Updates, FILES);

	assert_eq!(Cold.Stats.Manifest_Writes, 1);

	assert_eq!(Snapshot(&Cold), Baseline);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	assert_eq!(Artifact_Count(&Scratch), 0);

	let Warm = Scratch.Run(&Kinds, &Batched);

	assert_eq!(Warm.Stats.Cached, FILES);

	assert_eq!(Warm.Stats.Parsed, 0);

	assert_eq!(Warm.Stats.Symbols_Cached, SYMBOL_FILES);

	assert_eq!(Warm.Stats.Symbols_Parsed, 0);

	assert_eq!(Warm.Stats.Cache_Writes, 0);

	assert_eq!(Warm.Stats.Index_Hits, FILES);

	assert_eq!(Warm.Stats.Index_Misses, 0);

	assert_eq!(Warm.Stats.Index_Updates, 0);

	assert_eq!(Warm.Stats.Manifest_Writes, 0);

	assert_eq!(Warm.Stats.Cache_Errors, 0);

	assert_eq!(Snapshot(&Warm), Baseline);
}

#[test]
pub fn Advisory_Read_Only_Fallback() {

	let Scratch = Scratch::New("advisory");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Enabled = Scratch.Config(true);

	let Cold = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Cold.Stats.Cache_Errors, 0);

	assert_eq!(Cold.Stats.Cache_Read_Only, false);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// Hold the single writer handle while another scan runs: the scan falls
	// back to a read-only advisory session, reuses every warm record, skips
	// writes and prune, and counts the writer fallback once.
	let Held = Open_Session(&Scratch);

	let mut Pruning = Enabled.clone();

	Pruning.Max_Bytes = 1;

	let Concurrent = Scratch.Run(&Kinds, &Pruning);

	assert_eq!(Concurrent.Stats.Cache_Read_Only, true);

	assert_eq!(Concurrent.Stats.Cache_Errors, 1);

	assert_eq!(Concurrent.Stats.Cache_Writes, 0);

	assert_eq!(Concurrent.Stats.Index_Hits, FILES);

	assert_eq!(Concurrent.Stats.Index_Updates, 0);

	assert_eq!(Concurrent.Stats.Manifest_Writes, 0);

	assert_eq!(Concurrent.Stats.Cached, FILES);

	assert_eq!(Concurrent.Stats.Parsed, 0);

	assert_eq!(Concurrent.Stats.Symbols_Cached, SYMBOL_FILES);

	assert_eq!(Concurrent.Stats.Symbols_Parsed, 0);

	assert_eq!(Concurrent.Stats.Pruned, 0);

	assert_eq!(Snapshot(&Concurrent), Baseline);

	assert_eq!(
		Record_Count(&Scratch),

		RECORDS,

		"read-only prune removed nothing"
	);

	drop(Held);

	// After the writer is released the next scan is writable again.
	let Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Warm.Stats.Cache_Read_Only, false);

	assert_eq!(Warm.Stats.Cache_Errors, 0);

	assert_eq!(Warm.Stats.Cached, FILES);

	assert_eq!(Snapshot(&Warm), Baseline);

	// A cold scan while the writer is held persists nothing and still
	// produces the baseline outcome.
	let Empty_Scratch = Scratch::New("advisory-empty");

	Populate(&Empty_Scratch);

	let Empty_Baseline =
		Snapshot(&Empty_Scratch.Run(&Kinds, &Empty_Scratch.Config(false)));

	let Empty_Enabled = Empty_Scratch.Config(true);

	let Held = Open_Session(&Empty_Scratch);

	let Uncached = Empty_Scratch.Run(&Kinds, &Empty_Enabled);

	assert_eq!(Uncached.Stats.Cache_Read_Only, true);

	assert_eq!(Uncached.Stats.Cache_Errors, 1);

	assert_eq!(Uncached.Stats.Cache_Writes, 0);

	assert_eq!(Uncached.Stats.Index_Hits, 0);

	assert_eq!(Uncached.Stats.Index_Misses, FILES);

	assert_eq!(Uncached.Stats.Cached, 0);

	assert_eq!(Uncached.Stats.Parsed, FILES);

	assert_eq!(Uncached.Stats.Symbols_Parsed, SYMBOL_FILES);

	assert_eq!(Snapshot(&Uncached), Empty_Baseline);

	assert_eq!(Record_Count(&Empty_Scratch), 0);

	drop(Held);
}
