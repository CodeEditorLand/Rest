//! # Test::Watch: the verb that reaches the watcher
//!
//! ## Contract
//!
//! - `watch_is_listed_in_help`: `Root::ParserRootRow::command()` lists `Watch` and
//!   `Compile` as subcommands.
//! - `watch_verb_dispatches_to_the_watcher`: the parsed `Watch` verb handed to
//!   `Run::Fn` does not return within 500 ms (mechanism:
//!   `tokio::time::timeout`), proving the arm entered
//!   `Compiler::Lifecycle::Watch::Fn` and parked on its event channel.
//! - `a_watched_rebuild_writes_under_the_output_directory`:
//!   `Compiler::Lifecycle::Run::Attempt::Fn(<Compile::Struct>, false, |_| {})`
//!   on a single `.ts` entry writes `watched.js` under `<Output>`.
//! - `MUST` exercise the real parser and dispatcher, not a mock: a renamed verb
//!   or a dropped arm fails the probe (mechanism: `Root::ParserRootRow::command` and
//!   `Run::Fn`).
//! - `MUST NOT` leave the watcher running: the dispatched loop is cancelled
//!   when the timeout expires (mechanism: `tokio::time::timeout`).
//!
//! ## Limits
//!
//! - The dispatch probe proves the watcher parked, not that it rebuilds on a
//!   write; no file event is sent.
//! - Does not test the watch loop's rebuild-on-write path; the rebuild probe
//!   compiles one file through `Compiler::Lifecycle::Run::Attempt::Fn` only.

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

#[path = "Watch/WatchIsListedInHelp.rs"]
pub mod WatchIsListedInHelp;
#[path = "Watch/WatchVerbDispatchesToTheWatcher.rs"]
pub mod WatchVerbDispatchesToTheWatcher;
#[path = "Watch/AWatchedRebuildWritesUnderTheOutputDirectory.rs"]
pub mod AWatchedRebuildWritesUnderTheOutputDirectory;
