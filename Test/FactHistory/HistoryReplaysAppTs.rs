//! # Test::FactHistory::HistoryReplaysAppTs: the history recursor replays a real file and is deterministic

/// The history recursor replays a real file and is deterministic.
#[test]
pub fn Fn() {
	let Root = Editor();

	let Path = "src/vs/code/electron-main/app.ts";

	let Revisions =
		LibraryRest::Fact::Scan::History::Git::Revisions::Fn(&Root, Path)
			.expect("the history reads");

	assert!(
		Revisions.len() >= 2,
		"app.ts has history (got {} revisions)",
		Revisions.len()
	);

	let Newest = &Revisions[0];

	let A = LibraryRest::Fact::Scan::History::Replay::Replay::Fn(
		&Root,
		Path,
		&Newest.Rev,
		&Newest.Date,
	)
	.expect("the newest revision replays");

	assert_eq!(
		A,
		LibraryRest::Fact::Scan::History::Replay::Replay::Fn(
			&Root,
			Path,
			&Newest.Rev,
			&Newest.Date,
		)
		.expect("the newest revision replays again"),
		"replay is deterministic"
	);

	assert_eq!(A.Blob.len(), 64, "the blob sha256 is 64 hex chars");

	assert!(!A.Digest.is_empty(), "the receipt carries a digest");

	assert_eq!(A.Scanned, 1, "the newest revision parses");

	assert!(A.Validate().is_ok(), "the replayed receipt validates");

	let Oldest = Revisions.last().expect("at least one revision");

	let C = LibraryRest::Fact::Scan::History::Replay::Replay::Fn(
		&Root,
		Path,
		&Oldest.Rev,
		&Oldest.Date,
	)
	.expect("the oldest revision replays");

	assert!(C.Validate().is_ok(), "the oldest receipt validates");

	assert!(
		!LibraryRest::Fact::Scan::History::Report::Timeline::Fn(&[
			A.clone(),
			C.clone()
		])
		.is_empty(),
		"the timeline has rows for the replayed ids"
	);

	let Changes = LibraryRest::Fact::Scan::History::Report::Changes::Fn(&[
		A.clone(),
		C.clone(),
	]);

	assert_eq!(Changes.len(), 2, "one change row per revision");

	assert_eq!(
		Changes[0].Added.len(),
		A.IDs.len(),
		"the first change row lists every id as added"
	);
}

use std::path::PathBuf;

use crate::Support::Editor::Fn as Editor;
