//! # Test::FactScanCache::IndexTrust: trusted metadata Stamp hardening
//!
//! ## Contract
//!
//! - A same-size content rewrite that restores the original modification time
//!   still changes the trusted `Hosted::Derivation::Incremental::Stamp` change
//!   time/file identity, so the index misses, the file is read and
//!   re-collected, the outcome equals the uncached run on the tampered tree
//!   (where the old size+mtime match would have returned the stale record), and
//!   a warm scan returns to full index hits.
//! - An index entry whose stored stamp is untrusted (`Trusted == false` or
//!   `Is_File == false`) never matches: the scan reads and hashes the file,
//!   reuses the content-addressed contribution record, refreshes the trusted
//!   index entry and keeps the outcome equal to the baseline.
//! - A metadata-only change (same content, new modification time) reads the
//!   file once, re-collects nothing, refreshes the index stamp and keeps the
//!   outcome equal to the baseline.
//!
//! ## Limits
//!
//! - Scratch trees live under the OS temp directory; no test touches the pinned
//!   Editor tree, the store or `Generated/Fact`.

use LibraryRest::Fact::{Analysis::Kinds::Defaults, Scan::Cache};

use super::Support::{
	FILES,
	Index_Key,
	Open_Session,
	Populate,
	RECORDS,
	Read_Index,
	Record_Count,
	Scratch,
	Snapshot,
};

#[test]
fn Tampered_Same_Size_Restored_Mtime_Invalidates() {

	let Scratch = Scratch::New("index-trust-tamper");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Enabled = Scratch.Config(true);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Cold = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Cold), Baseline);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	let Path = Scratch.Src.join("vs/product/c.ts");

	let Original_Stamp = Hosted::Derivation::Incremental::Stamp::Read(&Path)
		.expect("c.ts stamp");

	let Original_Modified = std::fs::metadata(&Path)
		.expect("c.ts metadata")
		.modified()
		.expect("c.ts mtime");

	let Original_Text = std::fs::read_to_string(&Path).expect("read c.ts");

	let Tampered_Text = Original_Text.replace("return 1;", "return 2;");

	assert_ne!(Tampered_Text, Original_Text);

	assert_eq!(Tampered_Text.len(), Original_Text.len());

	Scratch.Write("vs/product/c.ts", &Tampered_Text);

	// Restore the original modification time so size + mtime alone would match;
	// the trusted stamp's change time/file identity still differs.
	{
		let File = std::fs::OpenOptions::new()
			.write(true)
			.open(&Path)
			.expect("open c.ts for mtime restore");

		File.set_modified(Original_Modified).expect("restore c.ts mtime");
	}

	let Tampered_Stamp = Hosted::Derivation::Incremental::Stamp::Read(&Path)
		.expect("tampered c.ts stamp");

	assert_eq!(Tampered_Stamp.Size, Original_Stamp.Size);

	assert_eq!(Tampered_Stamp.Modified, Original_Stamp.Modified);

	assert_eq!(Tampered_Stamp.Modified_Nanos, Original_Stamp.Modified_Nanos);

	if Original_Stamp.Trusted && Tampered_Stamp.Trusted {
		assert_ne!(
			Tampered_Stamp, Original_Stamp,

			"change time or file identity distinguishes the rewrite"
		);
	}

	let Tampered_Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Tampered = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Tampered), Tampered_Baseline);

	assert_eq!(Tampered.Stats.Cached, FILES - 1);

	assert_eq!(Tampered.Stats.Parsed, 1);

	assert_eq!(Tampered.Stats.Index_Hits, FILES - 1);

	assert_eq!(Tampered.Stats.Index_Misses, 1);

	assert_eq!(Tampered.Stats.Index_Updates, 1);

	assert_eq!(Tampered.Stats.Cache_Writes, 1);

	let (Entry, Content) =
		Read_Index(&Scratch, "vs/product/c.ts").expect("tampered c.ts index");

	assert_eq!(Content, Hosted::Digest::Bytes::Fn(Tampered_Text.as_bytes()));

	assert_eq!(Entry.Stamp, Tampered_Stamp);

	assert!(Entry.Trusted());

	let Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Warm), Tampered_Baseline);

	assert_eq!(Warm.Stats.Index_Hits, FILES);

	assert_eq!(Warm.Stats.Parsed, 0);

	assert_eq!(Warm.Stats.Index_Updates, 0);
}

#[test]
fn Untrusted_Index_Stamp_Falls_Back_To_Read() {

	let Scratch = Scratch::New("index-trust-untrusted");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Enabled = Scratch.Config(true);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let Cold = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Cold), Baseline);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	// A stored entry whose stamp is not trusted never matches: the scan reads
	// c.ts, reuses its content-addressed contribution record, heals the index
	// with the trusted current stamp and equals the baseline.
	let (mut Entry, Content) =
		Read_Index(&Scratch, "vs/product/c.ts").expect("c.ts index entry");

	Entry.Stamp.Trusted = false;

	let Key = Index_Key(&Scratch, "vs/product/c.ts");

	{
		let Session = Open_Session(&Scratch);

		let Record = Cache::Record::Index(
			&Key,

			&Enabled.Version,

			"vs/product/c.ts",

			&Content,

			Entry,
		);

		assert_eq!(Session.Write(&Record), Ok(true));
	}

	let Healed = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Healed), Baseline);

	assert_eq!(Healed.Stats.Index_Hits, FILES - 1);

	assert_eq!(Healed.Stats.Index_Misses, 1);

	assert_eq!(Healed.Stats.Index_Updates, 1);

	assert_eq!(Healed.Stats.Cached, FILES);

	assert_eq!(Healed.Stats.Parsed, 0);

	let (Trusted_Entry, _) =
		Read_Index(&Scratch, "vs/product/c.ts").expect("healed c.ts index");

	assert!(Trusted_Entry.Trusted());

	// A non-regular-file stamp is also untrusted and never matches.
	let (mut Entry, Content) =
		Read_Index(&Scratch, "vs/product/d.ts").expect("d.ts index entry");

	Entry.Stamp.Is_File = false;

	let Key = Index_Key(&Scratch, "vs/product/d.ts");

	{
		let Session = Open_Session(&Scratch);

		let Record = Cache::Record::Index(
			&Key,

			&Enabled.Version,

			"vs/product/d.ts",

			&Content,

			Entry,
		);

		assert_eq!(Session.Write(&Record), Ok(true));
	}

	let Healed = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Healed), Baseline);

	assert_eq!(Healed.Stats.Index_Hits, FILES - 1);

	assert_eq!(Healed.Stats.Index_Misses, 1);

	assert_eq!(Healed.Stats.Index_Updates, 1);

	assert_eq!(Healed.Stats.Cached, FILES);

	assert_eq!(Healed.Stats.Parsed, 0);

	let Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Warm), Baseline);

	assert_eq!(Warm.Stats.Index_Hits, FILES);

	assert_eq!(Warm.Stats.Index_Updates, 0);
}

#[test]
fn Metadata_Only_Touch_Refreshes_Index_Without_Reparse() {

	let Scratch = Scratch::New("index-trust-touch");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Enabled = Scratch.Config(true);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	let _ = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Record_Count(&Scratch), RECORDS);

	let Path = Scratch.Src.join("vs/product/c.ts");

	let Text = std::fs::read_to_string(&Path).expect("read c.ts");

	std::thread::sleep(std::time::Duration::from_millis(20));

	Scratch.Write("vs/product/c.ts", &Text);

	let Current_Stamp = Hosted::Derivation::Incremental::Stamp::Read(&Path)
		.expect("c.ts stamp");

	let Touched = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Touched), Baseline);

	assert_eq!(Touched.Stats.Cached, FILES);

	assert_eq!(Touched.Stats.Parsed, 0);

	assert_eq!(Touched.Stats.Symbols_Parsed, 0);

	assert_eq!(Touched.Stats.Cache_Writes, 0);

	assert_eq!(Touched.Stats.Index_Hits, FILES - 1);

	assert_eq!(Touched.Stats.Index_Misses, 1);

	assert_eq!(Touched.Stats.Index_Updates, 1);

	let (Entry, _) =
		Read_Index(&Scratch, "vs/product/c.ts").expect("touched c.ts index");

	assert_eq!(Entry.Stamp, Current_Stamp);

	let Warm = Scratch.Run(&Kinds, &Enabled);

	assert_eq!(Snapshot(&Warm), Baseline);

	assert_eq!(Warm.Stats.Index_Hits, FILES);

	assert_eq!(Warm.Stats.Index_Updates, 0);
}
