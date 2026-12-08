//! # Watch: the verb that reaches the watcher
//!
//! ## What this is
//!
//! The two probes a user-facing mode owes: the parser names the verb, and the
//! dispatcher hands it to the watcher instead of stopping at the parse.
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

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark
)]

use std::time::Duration;

use Library::CLI::{Command, Dispatch};

/// A verb the parser does not name cannot be invoked: `--help` is the whole
/// contract for what a person may ask for.
#[test]
fn watch_is_listed_in_help() {
	let Surface = Command::Surface();

	let Listed: Vec<&str> = Surface
		.get_subcommands()
		.map(|Each| Each.get_name())
		.collect();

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

	let Matches = Command::Surface()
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
		Dispatch::Match(Matches),
	)
	.await;

	assert!(
		Outcome.is_err(),
		"the watch verb returned instead of watching: {Outcome:?}"
	);
}
