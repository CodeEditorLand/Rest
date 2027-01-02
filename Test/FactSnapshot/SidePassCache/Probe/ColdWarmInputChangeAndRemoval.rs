//! # Test::FactSnapshot::SidePassCache::Probe::ColdWarmInputChangeAndRemoval: cold, warm, input change and removal decisions
//!
//! ## Contract
//!
//! - `Fn`: cold probe misses; recording a marker makes a warm probe hit with
//!   the exact stored rows; changing the semantic input file misses with
//!   `Input_Changed` and a new record makes it warm again; removing/changing
//!   the store output misses with `Output_Changed`/`Output_Missing` and
//!   restoring rows returns to a hit; removing/recreating the input file
//!   misses then hits; removing the store file misses with `Output_Missing`
//!   and rewriting the same rows returns to a hit. Hit probes leave the table
//!   digest and rows unchanged (equivalence with uncached rows and
//!   idempotency).

/// Cold misses, warm hits, semantic input changes and input or output removal decisions hold.
#[test]
pub fn Fn() {
	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "lifecycle");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,
		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input0 = Kind.Input_Digest(&Root);

	let Rows0 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 2)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows0).expect("write rows");

	// Cold probe: no marker yet.
	{
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input0, Some(&Snap));

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Cold);
	}

	// Record the semantic output; the warm probe hits and leaves the table
	// untouched.
	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input0,
			Some(&Snap),
			None
		));
	}

	let Digest0 =
		Store::Foundation::Family::Table_Digest::Fn(&Store, "LifecyclePhase")
			.expect("table digest");

	{
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input0, Some(&Snap));

		assert!(Decision.Is_Hit(), "warm probe hits: {:?}", Decision.Why());

		assert_eq!(Decision.Why(), Why_Rebuilt::Current);
	}

	assert_eq!(
		Store::Foundation::Family::Table_Digest::Fn(&Store, "LifecyclePhase")
			.expect("table digest"),
		Digest0,
		"a cache hit leaves the table digest unchanged"
	);

	assert_eq!(
		Store::Upstream::LifecyclePhase::Read(&Store).expect("read rows"),
		Rows0,
		"a cache hit leaves the rows unchanged"
	);

	// Input change: semantic input digest changes and the marker misses.
	std::fs::write(
		&Input_File,
		b"export enum LifecyclePhase { Starting = 1, Ready = 3 }\n",
	)
	.expect("change input");

	let Input1 = Kind.Input_Digest(&Root);

	assert_ne!(Input1, Input0);

	{
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Input_Changed);
	}

	let Rows1 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 3)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		.expect("write changed rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input1,
			Some(&Snap),
			None
		));
	}

	// Output removal: clearing the table changes the output digest and misses.
	Store::Upstream::LifecyclePhase::Write(&Store, &[]).expect("clear rows");

	{
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Output_Changed);
	}

	// Restoring the exact rows makes the existing marker a hit again.
	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		.expect("restore rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	// Input removal: a missing input changes the semantic digest and misses.
	std::fs::remove_file(&Input_File).expect("remove input");

	let Input_Missing = Kind.Input_Digest(&Root);

	assert_ne!(Input_Missing, Input1);

	{
		let Snap = Snapshot_Of(&Store);

		let Decision = SidePassCache::Probe(
			&Manager,
			&Root,
			Kind,
			&Input_Missing,
			Some(&Snap),
		);

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Input_Changed);
	}

	// Recreating the same input returns to the recorded input digest and hits.
	std::fs::write(
		&Input_File,
		b"export enum LifecyclePhase { Starting = 1, Ready = 3 }\n",
	)
	.expect("recreate input");

	assert_eq!(Kind.Input_Digest(&Root), Input1);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	// Store removal: without a snapshot the recorded output is missing and
	// misses.
	std::fs::remove_file(&Store).expect("remove store");

	{
		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, None);

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Output_Missing);
	}

	// Rewriting the same rows recreates the current output and the marker hits.
	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		.expect("rewrite rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Stage::Why_Rebuilt;
use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::{
	Cache::Manager::Fn as Manager,
	Cache::SnapshotOf::Fn as Snapshot_Of,
	Input::LifecycleInput::Fn as Lifecycle_Input,
	Row::LifecycleRow::Fn as Lifecycle_Row,
};
