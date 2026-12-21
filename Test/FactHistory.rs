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
