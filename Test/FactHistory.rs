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

#[path = "FactHistory/Support.rs"]
pub mod Support;
#[path = "FactHistory/HistoryReplaysAppTs.rs"]
pub mod HistoryReplaysAppTs;
#[path = "FactHistory/CliHistoryResumesAndEmitsJson.rs"]
pub mod CliHistoryResumesAndEmitsJson;
