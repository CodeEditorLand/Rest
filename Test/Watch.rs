//! # Test::Watch: the verb that reaches the watcher
//!
//! ## Contract
//!
//! - `watch_is_listed_in_help`: `Root::Struct::command()` lists `Watch` and
//!   `Compile` as subcommands.
//! - `watch_verb_dispatches_to_the_watcher`: the parsed `Watch` verb handed to
//!   `Run::Fn` does not return within 500 ms (mechanism:
//!   `tokio::time::timeout`), proving the arm entered `Compiler::Watch::Fn` and
//!   parked on its event channel.
//! - `a_watched_rebuild_writes_under_the_output_directory`:
//!   `Compiler::Run::Attempt(<Compile::Struct>, false, |_| {})` on a single
//!   `.ts` entry writes `watched.js` under `<Output>`.
//! - `MUST` exercise the real parser and dispatcher, not a mock: a renamed verb
//!   or a dropped arm fails the probe (mechanism: `Root::Struct::command` and
//!   `Run::Fn`).
//! - `MUST NOT` leave the watcher running: the dispatched loop is cancelled
//!   when the timeout expires (mechanism: `tokio::time::timeout`).
//!
//! ## Limits
//!
//! - The dispatch probe proves the watcher parked, not that it rebuilds on a
//!   write; no file event is sent.
//! - Does not test the watch loop's rebuild-on-write path; the rebuild probe
//!   compiles one file through `Compiler::Run::Attempt` only.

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

use std::time::Duration;

use clap::{CommandFactory, Parser};
use LibraryRest::{
	CLI::{Root, Run},
	Compiler,
	Configuration,
};

/// A verb the parser does not name cannot be invoked: `--help` is the whole
/// contract for what a person may ask for.
#[test]
fn watch_is_listed_in_help() {
	let Surface = Root::Struct::command();

	let Listed:Vec<String> = Surface
		.get_subcommands()
		.map(|Each| Each.get_name().to_string())
		.collect();

	assert!(
		Listed.contains(&String::from("Watch")),
		"`Watch` is missing from --help: {Listed:?}"
	);

	assert!(
		Listed.contains(&String::from("Compile")),
		"`Compile` is missing from --help: {Listed:?}"
	);
}

/// The verb must reach the watcher, not stop at the parser. A dispatched
/// watcher parks on its event channel until a write or a stop arrives, so it
/// cannot return on its own: the timeout expiring is the proof that the
/// `Watch` arm ran and entered `Compiler::Watch::Fn`. A rejected verb would
/// have failed the parse above; a verb with no arm would have returned `Ok`
/// immediately.
#[tokio::test]
async fn watch_verb_dispatches_to_the_watcher() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Output = Directory.path().join("out");

	let Parsed = Root::Struct::try_parse_from([
		"Rest",
		"Watch",
		"--Input",
		Directory.path().to_str().expect("path"),
		"--Output",
		Output.to_str().expect("path"),
	])
	.expect("`Watch` must parse");

	let Outcome =
		tokio::time::timeout(Duration::from_millis(500), Run::Fn(Parsed.Verb))
			.await;

	assert!(
		Outcome.is_err(),
		"the Watch verb returned instead of watching: {Outcome:?}"
	);
}

/// A rebuild of one changed file names it as its root, so the file keeps its
/// own name under the output directory. A build that writes beside the
/// directory instead of into it loses its own output.
#[tokio::test]
async fn a_watched_rebuild_writes_under_the_output_directory() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("watched.ts");

	std::fs::write(&Source, "export const Watched = 1;\n").expect("write");

	let Output = Directory.path().join("out");

	Compiler::Run::Attempt(
		Configuration::Compile::Struct {
			Entry:vec![vec![Source.to_string_lossy().to_string()]],

			Output:Output.to_string_lossy().to_string(),

			Pattern:".ts".to_string(),

			..Configuration::Compile::Struct::default()
		},
		false,
		|_| {},
	)
	.await
	.expect("rebuild");

	let Written:Vec<String> = std::fs::read_dir(Directory.path())
		.expect("read")
		.filter_map(|Each| Each.ok())
		.map(|Each| Each.file_name().to_string_lossy().to_string())
		.collect();

	assert!(
		Output.join("watched.js").exists(),
		"the rebuild did not write under the output directory: {Written:?}"
	);
}
