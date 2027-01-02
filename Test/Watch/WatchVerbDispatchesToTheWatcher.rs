//! # Test::Watch::WatchVerbDispatchesToTheWatcher: the verb must reach the watcher, not stop at the parser

/// The verb must reach the watcher, not stop at the parser. A dispatched
/// watcher parks on its event channel until a write or a stop arrives, so it
/// cannot return on its own: the timeout expiring is the proof that the
/// `Watch` arm ran and entered `Compiler::Lifecycle::Watch::Fn`. A rejected
/// verb would have failed the parse above; a verb with no arm would have
/// returned `Ok` immediately.
#[tokio::test]
pub async fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Output = Directory.path().join("out");

	let Parsed = Root::ParserRootRow::try_parse_from([
		"Rest",
		"Watch",
		"--Input",
		Directory.path().to_str().expect("path"),
		"--Output",
		Output.to_str().expect("path"),
	])
	.expect("`Watch` must parse");

	let Outcome = tokio::time::timeout(
		Duration::from_millis(500),
		Run::Fn::Fn(Parsed.Verb),
	)
	.await;

	assert!(
		Outcome.is_err(),
		"the Watch verb returned instead of watching: {Outcome:?}"
	);
}

use std::time::Duration;

use clap::{CommandFactory, Parser};
use LibraryRest::{
	CLI::{Parser::Root, Run},
	Compiler,
	Configuration,
};
