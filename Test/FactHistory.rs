//! # Test::FactHistory: the replayable history recursor over the pinned Editor
//!
//! ## Contract
//!
//! - `LibraryRest::Fact::Scan::History::Git::Revisions::Fn(Editor,
//!   "src/vs/code/electron-main/ app.ts")` returns at least two `(Rev, Date)`
//!   rows, newest first.
//! - `Replay` of the newest revision returns a receipt with a 64-hex blob
//!   SHA-256, a non-empty digest, `Scanned == 1` and the id list; replaying the
//!   same revision twice yields an identical receipt (determinism).
//! - `Timeline` over the newest and oldest receipts yields at least one row;
//!   `Changes` yields one row per receipt with the added ids of the first.
//! - `cli_history_resumes_and_emits_json`: `Rest History <Path>` writes >0
//!   receipt lines and a cursor on the first run, appends 0 new lines on a
//!   second run with the same cursor, and `--JSON` prints an object carrying
//!   the `Receipts`, `Timeline` and `Changes` keys.
//! - `cli_history_refuses_malformed_and_unknown_cursor`: the CLI refuses a
//!   malformed, foreign-field, empty-field or unknown-revision cursor without
//!   appending a receipt line, and refuses a malformed receipt line.
//! - `cursor_rejects_foreign_and_empty_fields`: the cursor record decodes only
//!   the exact `Blob`/`Date`/`Rev` schema, serializes in that order and refuses
//!   an empty field.
//! - `receipt_rejects_foreign_and_inconsistent_rows`: a receipt line with an
//!   unknown field fails decoding; `Validate` refuses unsorted or duplicated
//!   `IDs`, a mismatched `Digest` and an empty identity field.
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

#[path = "FactHistory/Support.rs"]
pub mod Support;
#[path = "FactHistory/HistoryReplaysAppTs.rs"]
pub mod HistoryReplaysAppTs;
#[path = "FactHistory/CLIHistoryResumesAndEmitsJSON.rs"]
pub mod CLIHistoryResumesAndEmitsJSON;

#[path = "FactHistory/CLIHistoryRefusesMalformedAndUnknownCursor.rs"]
pub mod CLIHistoryRefusesMalformedAndUnknownCursor;

#[path = "FactHistory/CursorRejectsForeignAndEmptyFields.rs"]
pub mod CursorRejectsForeignAndEmptyFields;

#[path = "FactHistory/ReceiptRejectsForeignAndInconsistentRows.rs"]
pub mod ReceiptRejectsForeignAndInconsistentRows;
