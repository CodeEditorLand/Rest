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
//! - `Commit_From_Refuses_Missing_Side_Pass_Input`: building the manifest for a
//!   staged tree refuses when a required side-pass input is absent, naming the
//!   input; nothing is written.
//! - `MUST` use temp directories only; no test writes the repository fact tree.
//!
//! ## Limits
//!
//! - A full `Stage::Commit` needs the repository's real side-pass inputs
//!   relative to the Land root, so the all-or-nothing commit path is covered by
//!   the manifest-last protocol and the host's atomic write helper rather than
//!   by a full scan in a test.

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
fn Temp(Name:&str) -> PathBuf {
	let Root = std::env::temp_dir().join(format!(
		"land-rest-factsnapshot-test-{}-{Name}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("temp dir");

	Root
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

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	std::fs::create_dir_all(Store_Path.parent().unwrap()).expect("store dir");

	Store::Upstream::FactSnapshot::Write_Manifest(&Store_Path, &Manifest)
		.expect("manifest write");

	let Read = Store::Upstream::FactSnapshot::Read_Manifest(&Store_Path)
		.expect("manifest read");

	assert_eq!(Read, Manifest);

	let Resolve = |_Module:&str| -> Option<PathBuf> { None };

	let Digest = |_Path:&std::path::Path| -> Result<String, String> {
		Err(String::from("unused"))
	};

	let No_Sources = Sources { Tables:&[], Resolve:&Resolve, Digest:&Digest };

	let Fresh:Freshness = Check_Manifest(&Read, &Directory, &Root, &No_Sources);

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
