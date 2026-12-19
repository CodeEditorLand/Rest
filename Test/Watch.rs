//! # Watch: the verb that reaches the watcher
//!
//! ## What this is
//!
//! The three probes a user-facing mode owes: the parser names the verb, the
//! dispatcher hands it to the watcher instead of stopping at the parse, and the
//! rebuild it runs lands in the output directory.
//!
//! ## Why it exists
//!
//! `Compiler::Watch::Fn` was reachable from no verb, so the loop, its event
//! channel and its stop signal could not run in production. A verb in `--help`
//! that never reaches the loop is the same failure with better manners.
//!
//! ## What it refuses
//!
//! - A watcher left running: the dispatched loop is cancelled by the timeout
//!   that proves it parked, so the probe cannot hang a test run.
//! - A mocked dispatch: the probe parses the real surface and calls the real
//!   dispatcher, so a renamed verb or a dropped arm fails here.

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

use Rest::{
	CLI::{Command, Dispatch},
	Compiler,
	Configuration,
};

/// A verb the parser does not name cannot be invoked: `--help` is the whole
/// contract for what a person may ask for.
#[test]
fn watch_is_listed_in_help() {
	let Surface = Command::Surface::Fn();

	let Listed:Vec<&str> =
		Surface.get_subcommands().map(|Each| Each.get_name()).collect();

	assert!(
		Listed.contains(&"watch"),
		"`watch` is missing from --help: {Listed:?}"
	);

	assert!(
		Listed.contains(&"compile"),
		"`compile` is missing from --help: {Listed:?}"
	);
}

/// The verb must reach the watcher, not stop at the parser. A dispatched
/// watcher parks on its event channel until a write or a stop arrives, so it
/// cannot return on its own: the timeout expiring is the proof that the
/// `watch` arm ran and entered `Compiler::Watch::Fn`. A rejected verb would
/// have failed the parse above; a verb with no arm would have returned `Ok`
/// immediately.
#[tokio::test]
async fn watch_verb_dispatches_to_the_watcher() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Output = Directory.path().join("out");

	let Matches = Command::Surface::Fn()
		.try_get_matches_from([
			"Rest",
			"watch",
			"--input",
			Directory.path().to_str().expect("path"),
			"--output",
			Output.to_str().expect("path"),
		])
		.expect("`watch` must parse");

	let Outcome = tokio::time::timeout(
		Duration::from_millis(500),
		Dispatch::Match::Fn(Matches),
	)
	.await;

	assert!(
		Outcome.is_err(),
		"the watch verb returned instead of watching: {Outcome:?}"
	);
}

/// A watched rebuild names the changed file as its root, so the file must keep
/// its own name under the output directory. A build that writes beside the
/// directory instead of into it is a mode that loses its own output.
#[tokio::test]
async fn a_watched_rebuild_writes_under_the_output_directory() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("watched.ts");

	std::fs::write(&Source, "export const Watched = 1;\n").expect("write");

	let Output = Directory.path().join("out");

	let Options = Configuration::Compile::Struct {
		Entry:vec![vec![Source.to_string_lossy().to_string()]],

		Pattern:".ts".to_string(),

		Output:Output.to_string_lossy().to_string(),

		..Configuration::Compile::Struct::default()
	};

	Compiler::Run::Attempt(Options, false, |_| {}).await.expect("rebuild");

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
