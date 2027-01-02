//! # LibraryRest::Test::FactSnapshot: staged fact generation and manifest freshness
//!
//! ## Contract
//!
//! - `Manifest_Round_Trips_And_Detects_Table_And_Input_Drift`: a manifest
//!   written through `Store::Upstream::FactSnapshot::Write_Manifest` reads back
//!   equal through `Read_Manifest`, verifies a matching tree, and reports
//!   `table-digest` / `input-digest` after tampering.
//! - `Stage_Drops_Uncommitted_Tree_And_Releases_Lock`: `Fact::Stage::Begin`
//!   creates the lock and a staging directory; dropping the stage without
//!   `Commit` removes the staging directory, releases the lock and leaves the
//!   final fact tree untouched (no partial table, no manifest).
//! - `Stage_Takes_Over_Dead_Lock_And_Cleans_Dead_PID_Staging`: a leftover
//!   `.fact.lock` recording a dead PID is taken over immediately and the
//!   matching `.staging-<pid>-<nanos>` directory is removed, while a live
//!   holder's staging directory and an unparseable staging name are preserved.
//! - `Commit_From_Refuses_Missing_Side_Pass_Input`: building the manifest for a
//!   staged tree refuses when a required side-pass input is absent, naming the
//!   input; nothing is written.
//! - `SidePassBatch`: the batched Rest Fact side-pass publish equals the
//!   sequential writes and `Seal::All`, is idempotent and rolls back all
//!   passes/manifests on failure.
//! - `SidePassCache`: per-derivation semantic input/output digests give cold,
//!   warm, input-change, input-removal, output-change/removal, store-removal
//!   and generated-file/object-removal cache decisions while leaving rows and
//!   digests unchanged on a hit; bounded prune removes removed-kind, stale and
//!   corrupt markers and sweeps orphaned/replaced cached objects while
//!   preserving unrelated stage-cache namespaces and their referenced objects;
//!   explicit invalidation hooks, corruption healing, stale generator/
//!   configuration invalidation, foreign-stage rejection, marker output,
//!   catalog output-shape and envelope-key validation, partial-input
//!   preservation, lease-respecting prune, corrupt-read metrics,
//!   corrupt-object/ missing-file prune, sharded fact-cache
//!   migration/compaction independence, Store shard migration/seal/
//!   manifest-tamper audit, sharded/direct equivalence, failed-batch atomicity,
//!   whole-stage hit zero summaries and Hosted/Performance metrics counters are
//!   covered.
//! - `MUST` use temp directories only; no test writes the repository fact tree.
//!
//! ## Limits
//!
//! - A full `Stage::Commit` needs the repository's real side-pass inputs
//!   relative to the Land root, so the all-or-nothing commit path is covered by
//!   the manifest-last protocol and the host's atomic write helper rather than
//!   by a full scan in a test.
//! - Liveness tests spawn one short-lived child (dead PID) and one long-running
//!   child (live PID), which is killed and waited for before the test ends.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::PathBuf;

use Hosted::FactSnapshot::{Check_Manifest, Freshness, Manifest, Sources};

/// One unique temp directory for a test.
fn Temp(Name: &str) -> PathBuf {
	Scratch::Dir::Fn("land-rest-factsnapshot-test", Name)
}

/// Spawns a short-lived child, waits for it to exit and returns its now-dead
/// PID so dead-holder takeover is proven through the real OS liveness probe.
fn Dead_PID() -> u32 {
	#[cfg(windows)]
	let mut Child = std::process::Command::new("cmd")
		.args(["/C", "exit", "0"])
		.spawn()
		.expect("spawn short-lived child");

	#[cfg(not(windows))]
	let mut Child = std::process::Command::new("sh")
		.args(["-c", "exit 0"])
		.spawn()
		.expect("spawn short-lived child");

	let PID = Child.id();

	let _ = Child.wait();

	assert!(
		!Hosted::Platform::Process::Native::Is_Alive::Fn(PID),
		"spawned child PID {PID} must be dead"
	);

	PID
}

/// Spawns a long-running child and returns its PID with the child handle; the
/// caller kills and waits for it before the test ends.
fn Live_Child() -> (u32, std::process::Child) {
	#[cfg(windows)]
	let Child = std::process::Command::new("ping")
		.args(["-n", "30", "127.0.0.1"])
		.stdout(std::process::Stdio::null())
		.spawn()
		.expect("spawn live child");

	#[cfg(not(windows))]
	let Child = std::process::Command::new("sleep")
		.arg("30")
		.spawn()
		.expect("spawn live child");

	let PID = Child.id();

	assert!(
		Hosted::Platform::Process::Native::Is_Alive::Fn(PID),
		"spawned child PID {PID} must be alive"
	);

	(PID, Child)
}

#[test]
fn Manifest_Round_Trips_And_Detects_Table_And_Input_Drift() {
	let Root = Temp("manifest");

	let Directory = Root.join("Fact");

	std::fs::create_dir_all(&Directory).expect("fact dir");

	let Table_Bytes = b"[{\"ID\":\"synthetic.command\"}]\n";

	std::fs::write(Directory.join("commands.json"), Table_Bytes)
		.expect("table write");

	let Input_Bytes = b"{\"identifier\":\"land\"}\n";

	std::fs::write(Root.join("input.json"), Input_Bytes).expect("input write");

	let mut Manifest = Manifest::New("Rest Fact", "1");

	Manifest.Add_Table("commands.json", 1, Table_Bytes);

	Manifest.Add_Input("input.json", Input_Bytes);

	let mut Streamed = Manifest::New("Rest Fact", "1");

	Streamed
		.Add_Input_File("input.json", &Root.join("input.json"))
		.expect("streamed input digest");

	assert_eq!(
		Streamed.Inputs, Manifest.Inputs,
		"streaming input digest equals Add_Input over the same bytes"
	);

	let mut File_Manifest = Manifest::New("Rest Fact", "1");

	File_Manifest
		.Add_Table_File("commands.json", 1, &Directory.join("commands.json"))
		.expect("streamed table digest");

	assert_eq!(
		File_Manifest.Tables, Manifest.Tables,
		"streamed table digest and row count equal Add_Table over the same bytes"
	);

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	std::fs::create_dir_all(Store_Path.parent().unwrap()).expect("store dir");

	Store::Upstream::FactSnapshot::Write_Manifest(&Store_Path, &Manifest)
		.expect("manifest write");

	let Read = Store::Upstream::FactSnapshot::Read_Manifest(&Store_Path)
		.expect("manifest read");

	assert_eq!(Read, Manifest);

	let Resolve = |_Module: &str| -> Option<PathBuf> { None };

	let Digest = |_Path: &std::path::Path| -> Result<String, String> {
		Err(String::from("unused"))
	};

	let No_Sources =
		Sources { Tables: &[], Resolve: &Resolve, Digest: &Digest };

	let Fresh: Freshness =
		Check_Manifest(&Read, &Directory, &Root, &No_Sources);

	assert!(Fresh.Fresh, "{:?}", Fresh.Problems);

	assert_eq!(Fresh.Tables, 1);

	// Tamper the table without committing a new manifest.
	std::fs::write(Directory.join("commands.json"), b"[]\n")
		.expect("tamper table");

	let Tampered = Check_Manifest(&Read, &Directory, &Root, &No_Sources);

	assert!(
		Tampered.Problems.iter().any(|Each| Each.Code == "table-digest"),
		"{:?}",
		Tampered.Problems
	);

	// Restore the table, then tamper the side-pass input.
	std::fs::write(Directory.join("commands.json"), Table_Bytes)
		.expect("restore table");

	std::fs::write(Root.join("input.json"), b"{}\n").expect("tamper input");

	let Tampered = Check_Manifest(&Read, &Directory, &Root, &No_Sources);

	assert!(
		Tampered.Problems.iter().any(|Each| Each.Code == "input-digest"),
		"{:?}",
		Tampered.Problems
	);
}

#[test]
fn Stage_Drops_Uncommitted_Tree_And_Releases_Lock() {
	let Root = Temp("stage");

	let Final = Root.join("Generated/Fact");

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Stage = LibraryRest::Fact::Stage::Begin(&Final, &Store_Path)
		.expect("begin stage");

	assert!(Final.join(".fact.lock").is_file(), "lock must exist");

	let Staging = Stage.Dir().to_path_buf();

	std::fs::write(Staging.join("services.json"), "[]").expect("stage table");

	std::fs::write(Staging.join("commands.json"), "[]").expect("stage table");

	assert!(
		Staging.is_dir(),
		"staging directory must exist while the stage is open"
	);

	// Dropping without Commit simulates a failed required pass: nothing from
	// the staging directory may reach the final tree.
	drop(Stage);

	assert!(!Staging.exists(), "staging directory must be removed");

	assert!(!Final.join(".fact.lock").exists(), "lock must be released");

	assert!(!Final.join("services.json").exists());

	assert!(!Final.join("commands.json").exists());

	assert!(
		Store::Upstream::FactSnapshot::Read_Manifest(&Store_Path).is_err(),
		"an uncommitted stage must not publish a fact snapshot row"
	);

	// The lock is reacquirable after the failed stage.
	let Second = LibraryRest::Fact::Stage::Begin(&Final, &Store_Path)
		.expect("begin again");

	drop(Second);

	assert!(!Final.join(".fact.lock").exists());
}

#[test]
fn Stage_Takes_Over_Dead_Lock_And_Cleans_Dead_PID_Staging() {
	let Root = Temp("stage-dead");

	let Final = Root.join("Generated/Fact");

	std::fs::create_dir_all(&Final).expect("fact dir");

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Dead = Dead_PID();

	let Seeded = format!("pid={Dead} at=0\n");

	std::fs::write(Final.join(".fact.lock"), &Seeded).expect("seed dead lock");

	let Dead_Staging = Final.join(format!(".staging-{Dead}-1"));

	std::fs::create_dir_all(&Dead_Staging).expect("seed dead staging");

	std::fs::write(Dead_Staging.join("commands.json"), "[]")
		.expect("seed dead staged table");

	let (Live, mut Live_Process) = Live_Child();

	let Live_Staging = Final.join(format!(".staging-{Live}-1"));

	std::fs::create_dir_all(&Live_Staging).expect("seed live staging");

	let Foreign_Staging = Final.join(".staging-foreign-1");

	std::fs::create_dir_all(&Foreign_Staging).expect("seed foreign staging");

	let Stage = LibraryRest::Fact::Stage::Begin(&Final, &Store_Path)
		.expect("dead lock is taken over");

	assert!(
		!Dead_Staging.exists(),
		"dead PID staging directory must be removed"
	);

	assert!(
		Live_Staging.is_dir(),
		"live PID staging directory must be preserved"
	);

	assert!(
		Foreign_Staging.is_dir(),
		"unparseable staging name must be preserved"
	);

	let Text =
		std::fs::read_to_string(Final.join(".fact.lock")).expect("lock text");

	assert!(
		Text.contains(&format!("pid={}", std::process::id())),
		"new holder records its PID: {Text}"
	);

	let Staging = Stage.Dir().to_path_buf();

	assert!(Staging.is_dir());

	drop(Stage);

	assert!(!Staging.exists(), "own staging directory must be removed");

	assert!(!Final.join(".fact.lock").exists(), "lock must be released");

	let _ = Live_Process.kill();

	let _ = Live_Process.wait();

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Commit_From_Refuses_Missing_Side_Pass_Input() {
	let Staging = Temp("staging");

	std::fs::write(Staging.join("services.json"), "[]").expect("staged table");

	let Land = Temp("land-empty");

	let Refused =
		LibraryRest::Fact::Manifest::Commit_From(&Staging, &Land, 1, 0)
			.expect_err("missing inputs must refuse");

	assert!(Refused.contains("fact input"), "{Refused}");

	assert!(
		!Staging.join("manifest.json").exists(),
		"a refused manifest must not be written"
	);
}

#[path = "FactSnapshot/StageCache.rs"]
mod StageCache;

#[path = "FactSnapshot/SidePassBatch.rs"]
mod SidePassBatch;

#[path = "FactSnapshot/SidePassCache.rs"]
mod SidePassCache;

#[path = "FactSnapshot/VSCodeProcessModel.rs"]
mod VSCodeProcessModel;

use TestSupport::Scratch;
