//! # Test::FactScanCache::IndexIncremental: per-file index fast path, index
//! updates, removals, renames and corrupt index records
//!
//! ## Contract
//!
//! - A cold scan writes one path-keyed index record per candidate (size,
//!   modification time, content hash, needs-symbols flag, coverage summary)
//!   plus the indexed-path manifest; the record fields equal the file metadata
//!   and content digest, a syntax-error file is indexed as skipped and a plain
//!   file needs no symbols.
//! - An unchanged warm scan reads no file text (`Bytes_Read == 0`), reuses
//!   every contribution and symbol record (`Cached == FILES`, `Parsed == 0`,
//!   `Symbols_Cached == SYMBOL_FILES`, `Symbols_Parsed == 0`), writes no record
//!   (`Cache_Writes == 0`, `Index_Updates == 0`, `Manifest_Writes == 0`),
//!   reports every file as an index hit and equals the uncached snapshot.
//! - A changed file is read, hashed and re-collected alone; its index record is
//!   updated and the outcome equals the uncached run on the edited tree.
//! - Rewriting a file with identical content and a new modification time reads
//!   it once but re-collects nothing and only refreshes its index entry.
//! - A removed path is dropped from the manifest and its index record is
//!   removed from the cache; the outcome equals the uncached reduced tree.
//! - A renamed path (same content hash, new path) is detected (`Removed == 1`,
//!   `Renamed == 1`), its old index record is removed, its new index entry is
//!   written and the outcome equals the uncached renamed tree; the next warm
//!   scan is fully indexed.
//! - A corrupt per-file index record is a miss that reads the file once, heals
//!   the index record and still equals the uncached snapshot; a swapped index
//!   record for another path is rejected by path identity and healed; a corrupt
//!   manifest disables removal detection for that scan, is rewritten and leaves
//!   the outcome unchanged.
//! - Bounded parallel workers produce the same indexed warm outcome as one
//!   worker.
//!
//! ## Limits
//!
//! - Scratch trees live under the OS temp directory; no test touches the pinned
//!   Editor tree, the store or `Generated/Fact`.

use LibraryRest::Fact::{Analysis::Kinds::Defaults, Scan::Cache};

use super::Support::{
	FILES,
	Index_Key,
	Manifest_Key,
	Manifest_Paths,
	Open_Session,
	Populate,
	RECORDS,
	Read_Index,
	Read_Raw,
	Record_Count,
	SYMBOL_FILES,
	Scratch,
	Snapshot,
};

#[test]
pub fn Fn() {

	let Scratch = Scratch::New("index-incremental");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Enabled = Scratch.Config(true);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	// 1. Cold scan: index entries and manifest written; entry fields equal the
	// file metadata and content digest.
	let Cold = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Cold), Baseline);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	assert_eq!(Cold.Stats.Index_Hits, 0);

	assert_eq!(Cold.Stats.Index_Misses, FILES);

	assert_eq!(Cold.Stats.Index_Updates, FILES);

	assert_eq!(Cold.Stats.Manifest_Writes, 1);

	let Read_Text = |Relative: &str| {
		std::fs::read_to_string(Scratch.Src.join(Relative))
			.expect("read candidate")
	};

	let A_Text = Read_Text("vs/product/a.ts");

	let A_Stamp = Hosted::Derivation::Incremental::Stamp::Read(
		&Scratch.Src.join("vs/product/a.ts"),
	)
	.expect("a.ts stamp");

	let (A_Entry, A_Content) =
		Read_Index(&Scratch, "vs/product/a.ts").expect("a.ts index entry");

	assert_eq!(A_Content, Hosted::Digest::Bytes::Fn(A_Text.as_bytes()));

	assert_eq!(A_Entry.Stamp, A_Stamp);

	assert_eq!(A_Entry.Stamp.Size, A_Text.len() as u64);

	assert!(A_Entry.Trusted());

	assert!(A_Entry.Needs_Symbols);

	assert!(A_Entry.Scanned);

	assert!(!A_Entry.Skipped);

	let (Plain_Entry, _) =
		Read_Index(&Scratch, "vs/product/c.ts").expect("c.ts index entry");

	assert!(!Plain_Entry.Needs_Symbols);

	assert!(Plain_Entry.Scanned);

	let (Broken_Entry, _) = Read_Index(&Scratch, "vs/product/broken.ts")
		.expect("broken.ts index entry");

	assert!(Broken_Entry.Skipped);

	assert!(!Broken_Entry.Scanned);

	assert!(!Broken_Entry.Needs_Symbols);

	let Manifest = Manifest_Paths(&Scratch).expect("cold manifest");

	assert_eq!(Manifest.len(), FILES);

	for Relative in [
		"vs/product/a.ts",

		"vs/product/b.ts",

		"vs/product/broken.ts",

		"vs/product/c.ts",

		"vs/product/d.ts",
	] {
		assert!(Manifest.iter().any(|Each| Each == Relative));
	}

	// 2. Unchanged warm scan: index hits, no text read, no record written.
	let Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Warm), Baseline);

	assert_eq!(Warm.Stats.Index_Hits, FILES);

	assert_eq!(Warm.Stats.Index_Misses, 0);

	assert_eq!(Warm.Stats.Index_Updates, 0);

	assert_eq!(Warm.Stats.Manifest_Writes, 0);

	assert_eq!(Warm.Stats.Bytes_Read, 0);

	assert_eq!(Warm.Stats.Bytes_Cached, Cold.Stats.Bytes_Read);

	assert_eq!(Warm.Stats.Cached, FILES);

	assert_eq!(Warm.Stats.Parsed, 0);

	assert_eq!(Warm.Stats.Symbols_Cached, SYMBOL_FILES);

	assert_eq!(Warm.Stats.Symbols_Parsed, 0);

	assert_eq!(Warm.Stats.Cache_Writes, 0);

	assert_eq!(Warm.Stats.Cache_Errors, 0);

	// 3. Changed content: only the changed file is read and re-collected.
	Scratch.Write(
		"vs/product/c.ts",

		"export function plain():number {\n\treturn 42;\n}\n",
	);

	let Edited_Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Edited = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Edited), Edited_Baseline);

	assert_eq!(Edited.Stats.Cached, FILES - 1);

	assert_eq!(Edited.Stats.Parsed, 1);

	assert_eq!(Edited.Stats.Index_Hits, FILES - 1);

	assert_eq!(Edited.Stats.Index_Misses, 1);

	assert_eq!(Edited.Stats.Index_Updates, 1);

	assert_eq!(Edited.Stats.Manifest_Writes, 0);

	assert_eq!(Edited.Stats.Cache_Writes, 1);

	let C_Text = Read_Text("vs/product/c.ts");

	let (C_Entry, C_Content) =
		Read_Index(&Scratch, "vs/product/c.ts").expect("updated c.ts index");

	assert_eq!(C_Content, Hosted::Digest::Bytes::Fn(C_Text.as_bytes()));

	assert_eq!(C_Entry.Stamp.Size, C_Text.len() as u64);

	// 4. Metadata-only change: identical content, new modification time.
	std::thread::sleep(std::time::Duration::from_millis(20));

	Scratch.Write("vs/product/c.ts", &C_Text);

	let Touched = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Touched), Edited_Baseline);

	assert_eq!(Touched.Stats.Cached, FILES);

	assert_eq!(Touched.Stats.Parsed, 0);

	assert_eq!(Touched.Stats.Symbols_Parsed, 0);

	assert_eq!(Touched.Stats.Cache_Writes, 0);

	assert_eq!(Touched.Stats.Index_Hits, FILES - 1);

	assert_eq!(Touched.Stats.Index_Misses, 1);

	assert_eq!(Touched.Stats.Index_Updates, 1);

	assert_eq!(Touched.Stats.Manifest_Writes, 0);

	assert_eq!(Touched.Stats.Bytes_Read, C_Text.len() as u64);

	// 5. Removed file: manifest and index entry dropped, outcome equals the
	// uncached reduced tree.
	std::fs::remove_file(Scratch.Src.join("vs/product/c.ts"))
		.expect("remove c.ts");

	let Removed_Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Removed = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Removed), Removed_Baseline);

	assert_eq!(Removed.Stats.Files, FILES - 1);

	assert_eq!(Removed.Stats.Removed, 1);

	assert_eq!(Removed.Stats.Renamed, 0);

	assert_eq!(Removed.Stats.Manifest_Writes, 1);

	assert_eq!(Removed.Stats.Index_Hits, FILES - 1);

	assert_eq!(Removed.Stats.Index_Misses, 0);

	assert_eq!(Removed.Stats.Index_Updates, 0);

	let Removed_Manifest =
		Manifest_Paths(&Scratch).expect("manifest after removal");

	assert_eq!(Removed_Manifest.len(), FILES - 1);

	assert!(!Removed_Manifest.iter().any(|Each| Each == "vs/product/c.ts"));

	{
		let Session = Open_Session(&Scratch);

		assert!(
			Cache::Store::Read::Fn(
				&Session,

				"vs/product/c.ts",

				&Index_Key(&Scratch, "vs/product/c.ts"),
			)
			.is_none(),

			"the removed path's index record is gone"
		);
	}

	// The removed path's index record is gone; its content-addressed
	// contribution records stay until the bounded prune (the edited c.ts left
	// its old content record beside the new one).
	assert_eq!(Record_Count(&Scratch), RECORDS);

	// 6. Renamed file: same content hash at a new path is detected; old index
	// record removed, new index entry written, next scan fully indexed.
	let A_Renamed_Text = Read_Text("vs/product/a.ts");

	std::fs::remove_file(Scratch.Src.join("vs/product/a.ts"))
		.expect("remove a.ts");

	Scratch.Write("vs/product/renamed.ts", &A_Renamed_Text);

	let Renamed_Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Renamed = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Renamed), Renamed_Baseline);

	assert_eq!(Renamed.Stats.Removed, 1);

	assert_eq!(Renamed.Stats.Renamed, 1);

	assert_eq!(Renamed.Stats.Manifest_Writes, 1);

	assert_eq!(Renamed.Stats.Index_Updates, 1);

	let (Renamed_Entry, Renamed_Content) =
		Read_Index(&Scratch, "vs/product/renamed.ts")
			.expect("renamed index entry");

	assert_eq!(
		Renamed_Content,

		Hosted::Digest::Bytes::Fn(A_Renamed_Text.as_bytes())
	);

	assert_eq!(Renamed_Entry.Stamp.Size, A_Renamed_Text.len() as u64);

	assert!(Renamed_Entry.Needs_Symbols);

	{
		let Session = Open_Session(&Scratch);

		assert!(
			Cache::Store::Read::Fn(
				&Session,

				"vs/product/a.ts",

				&Index_Key(&Scratch, "vs/product/a.ts"),
			)
			.is_none(),

			"the old path's index record is gone"
		);
	}

	let Renamed_Manifest =
		Manifest_Paths(&Scratch).expect("manifest after rename");

	assert!(
		Renamed_Manifest.iter().any(|Each| Each == "vs/product/renamed.ts")
	);

	assert!(!Renamed_Manifest.iter().any(|Each| Each == "vs/product/a.ts"));

	let Renamed_Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Renamed_Warm), Renamed_Baseline);

	assert_eq!(Renamed_Warm.Stats.Index_Hits, FILES - 1);

	assert_eq!(Renamed_Warm.Stats.Index_Misses, 0);

	assert_eq!(Renamed_Warm.Stats.Index_Updates, 0);

	assert_eq!(Renamed_Warm.Stats.Manifest_Writes, 0);

	assert_eq!(Renamed_Warm.Stats.Cached, FILES - 1);

	assert_eq!(Renamed_Warm.Stats.Parsed, 0);

	assert_eq!(Renamed_Warm.Stats.Cache_Writes, 0);

	// 7. Corrupt per-file index record: miss that reads the file once, reuses
	// the content-addressed records, heals the index entry and equals the
	// uncached snapshot.
	{
		let Session = Open_Session(&Scratch);

		assert_eq!(
			Session.Write_Raw(
				"vs/product/d.ts",

				&Index_Key(&Scratch, "vs/product/d.ts"),

				b"corrupt index",
			),

			Ok(true)
		);
	}

	let Healed_Index = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Healed_Index), Renamed_Baseline);

	assert_eq!(Healed_Index.Stats.Cached, FILES - 1);

	assert_eq!(Healed_Index.Stats.Parsed, 0);

	assert_eq!(Healed_Index.Stats.Index_Hits, FILES - 2);

	assert_eq!(Healed_Index.Stats.Index_Misses, 1);

	assert_eq!(Healed_Index.Stats.Index_Updates, 1);

	assert_eq!(Healed_Index.Stats.Manifest_Writes, 0);

	assert_eq!(Healed_Index.Stats.Cache_Writes, 0);

	let D_Text = Read_Text("vs/product/d.ts");

	let (_, D_Content) =
		Read_Index(&Scratch, "vs/product/d.ts").expect("healed d.ts index");

	assert_eq!(D_Content, Hosted::Digest::Bytes::Fn(D_Text.as_bytes()));

	// 8. Swapped index record for another path: rejected by path identity and
	// healed.
	let B_Index_Key = Index_Key(&Scratch, "vs/product/b.ts");

	let B_Index_Bytes = Read_Raw(&Scratch, "vs/product/b.ts", &B_Index_Key)
		.expect("b.ts index record bytes");

	{
		let Session = Open_Session(&Scratch);

		assert_eq!(
			Session.Write_Raw(
				"vs/product/d.ts",

				&Index_Key(&Scratch, "vs/product/d.ts"),

				&B_Index_Bytes,
			),

			Ok(true)
		);
	}

	let Swapped_Index = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Swapped_Index), Renamed_Baseline);

	assert_eq!(Swapped_Index.Stats.Cached, FILES - 1);

	assert_eq!(Swapped_Index.Stats.Parsed, 0);

	assert_eq!(Swapped_Index.Stats.Index_Hits, FILES - 2);

	assert_eq!(Swapped_Index.Stats.Index_Misses, 1);

	assert_eq!(Swapped_Index.Stats.Index_Updates, 1);

	assert_eq!(Swapped_Index.Stats.Cache_Writes, 0);

	// 9. Corrupt manifest: removal detection is disabled for that scan, the
	// manifest is rewritten and the outcome is unchanged.
	{
		let Session = Open_Session(&Scratch);

		assert_eq!(
			Session.Write_Raw("", &Manifest_Key(&Scratch), b"corrupt manifest"),

			Ok(true)
		);
	}

	let Healed_Manifest = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Healed_Manifest), Renamed_Baseline);

	assert_eq!(Healed_Manifest.Stats.Index_Hits, FILES - 1);

	assert_eq!(Healed_Manifest.Stats.Index_Misses, 0);

	assert_eq!(Healed_Manifest.Stats.Index_Updates, 0);

	assert_eq!(Healed_Manifest.Stats.Manifest_Writes, 1);

	assert_eq!(Healed_Manifest.Stats.Removed, 0);

	assert_eq!(Healed_Manifest.Stats.Renamed, 0);

	assert_eq!(
		Manifest_Paths(&Scratch).expect("healed manifest").len(),

		FILES - 1
	);

	// 10. Bounded parallel workers produce the same indexed warm outcome.
	let mut Parallel_Config = Enabled.clone();

	Parallel_Config.Threads = 4;

	let Parallel_Warm = Scratch.Run(&Kinds, &Parallel_Config);

	assert_eq!(Parallel_Warm.Stats.Threads, 4);

	assert_eq!(Parallel_Warm.Stats.Index_Hits, FILES - 1);

	assert_eq!(Parallel_Warm.Stats.Index_Misses, 0);

	assert_eq!(Parallel_Warm.Stats.Parsed, 0);

	assert_eq!(Snapshot(&Parallel_Warm), Renamed_Baseline);
}
