//! # Test::FactHistory: the replayable history recursor over the pinned Editor
//!
//! ## Contract
//!
//! - `Rest::Fact::Scan::History::Revisions(Editor, "src/vs/code/electron-main/
//!   app.ts")` returns at least two `(Rev, Date)` rows, newest first.
//! - `Replay` of the newest revision returns a receipt with a 64-hex blob
//!   SHA-256, a non-empty digest, `Scanned == 1` and the id list; replaying the
//!   same revision twice yields an identical receipt (determinism).
//! - `Timeline` over the newest and oldest receipts yields at least one row;
//!   `Changes` yields one row per receipt with the added ids of the first.
//! - `cli_history_resumes_and_emits_json`: `Rest History <Path>` writes >0
//!   receipt lines and a cursor on the first run, appends 0 new lines on a
//!   second run with the same cursor, and `--Json` prints an object carrying
//!   the `Receipts`, `Timeline` and `Changes` keys.
//! - `MUST` fail on any violation; no silent skip.
//!
//! ## Limits
//!
//! - Needs the pinned Editor's git history (a shallow checkout yields fewer
//!   revisions); reads the real repository with the process `git`.
//! - Replays one file (`app.ts`), not the whole tree.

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

/// The pinned Editor checkout.
fn Editor() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor")
}

/// The history recursor replays a real file and is deterministic.
#[test]
fn history_replays_app_ts() {
	let Root = Editor();

	let Path = "src/vs/code/electron-main/app.ts";

	let Revisions = Rest::Fact::Scan::History::Revisions(&Root, Path)
		.expect("the history reads");

	assert!(
		Revisions.len() >= 2,
		"app.ts has history (got {} revisions)",
		Revisions.len()
	);

	let Newest = &Revisions[0];

	let A = Rest::Fact::Scan::History::Replay(
		&Root, Path, &Newest.Rev, &Newest.Date,
	)
	.expect("the newest revision replays");

	let B = Rest::Fact::Scan::History::Replay(
		&Root, Path, &Newest.Rev, &Newest.Date,
	)
	.expect("the newest revision replays again");

	assert_eq!(A, B, "replay is deterministic");

	assert_eq!(A.Blob.len(), 64, "the blob sha256 is 64 hex chars");

	assert!(!A.Digest.is_empty(), "the receipt carries a digest");

	assert_eq!(A.Scanned, 1, "the newest revision parses");

	let Oldest = Revisions.last().expect("at least one revision");

	let C = Rest::Fact::Scan::History::Replay(
		&Root, Path, &Oldest.Rev, &Oldest.Date,
	)
	.expect("the oldest revision replays");

	let Timeline = Rest::Fact::Scan::History::Timeline(&[A.clone(), C.clone()]);

	assert!(
		!Timeline.is_empty(),
		"the timeline has rows for the replayed ids"
	);

	let Changes = Rest::Fact::Scan::History::Changes(&[A.clone(), C.clone()]);

	assert_eq!(Changes.len(), 2, "one change row per revision");

	assert_eq!(
		Changes[0].Added.len(),
		A.Ids.len(),
		"the first change row lists every id as added"
	);
}

/// The `History` CLI verb replays with a resumable cursor and emits JSON.
#[test]
fn cli_history_resumes_and_emits_json() {
	let Root = Editor();

	let Path = "src/vs/code/electron-main/app.ts";

	let Binary = env!("CARGO_BIN_EXE_Rest");

	let Scratch = tempfile::tempdir().expect("the scratch directory is created");

	let Out = Scratch.path().join("app.jsonl");

	let Cursor = Scratch.path().join("app.cursor.json");

	let Run = |Extra:&[&str]| -> std::process::Output {
		let Output = std::process::Command::new(Binary)
			.args([
				"History",
				Path,
				"--Out",
				Out.to_str().expect("the out path is utf-8"),
				"--Cursor",
				Cursor.to_str().expect("the cursor path is utf-8"),
				"--GitRoot",
				Root.to_str().expect("the git root is utf-8"),
			])
			.args(Extra)
			.output()
			.expect("the Rest binary runs");

		assert!(
			Output.status.success(),
			"Rest History failed: {}",
			String::from_utf8_lossy(&Output.stderr)
		);

		Output
	};

	let First = Run(&[]);

	let First_Lines = std::fs::read_to_string(&Out)
		.expect("the receipt file is written")
		.lines()
		.count();

	assert!(
		First_Lines > 0,
		"the first run writes receipt lines (got {First_Lines})"
	);

	assert!(Cursor.exists(), "the first run writes a cursor");

	assert!(
		String::from_utf8_lossy(&First.stdout).contains("replayed="),
		"the first run prints a summary"
	);

	let Second = Run(&[]);

	let Second_Lines = std::fs::read_to_string(&Out)
		.expect("the receipt file is read")
		.lines()
		.count();

	assert_eq!(
		Second_Lines, First_Lines,
		"the second run appends 0 new lines"
	);

	assert!(
		String::from_utf8_lossy(&Second.stdout).contains("replayed=0"),
		"the second run replays nothing"
	);

	let Json = Run(&["--Json"]);

	let Value: serde_json::Value =
		serde_json::from_slice(&Json.stdout).expect("the Json output parses");

	assert!(
		Value
			.get("Receipts")
			.expect("the Receipts key is present")
			.is_array(),
		"Receipts is an array"
	);

	assert!(
		Value
			.get("Timeline")
			.expect("the Timeline key is present")
			.is_array(),
		"Timeline is an array"
	);

	assert!(
		Value
			.get("Changes")
			.expect("the Changes key is present")
			.is_array(),
		"Changes is an array"
	);

	assert!(
		!Value["Receipts"]
			.as_array()
			.expect("Receipts is an array")
			.is_empty(),
		"the Json receipts carry the history"
	);
}
