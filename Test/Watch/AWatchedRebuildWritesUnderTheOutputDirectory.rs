//! # Test::Watch::AWatchedRebuildWritesUnderTheOutputDirectory: a rebuild of one changed file names it as its root, so the file keeps its own name under the output directory

/// A rebuild of one changed file names it as its root, so the file keeps its
/// own name under the output directory. A build that writes beside the
/// directory instead of into it loses its own output.
#[tokio::test]
pub async fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("watched.ts");

	std::fs::write(&Source, "export const Watched = 1;\n").expect("write");

	let Output = Directory.path().join("out");

	Compiler::Lifecycle::Run::Attempt::Fn(
		Configuration::Request::Compile::RequestCompileRow {
			Entry: vec![vec![Source.to_string_lossy().to_string()]],

			Output: Output.to_string_lossy().to_string(),

			Pattern: ".ts".to_string(),

			..Configuration::Request::Compile::RequestCompileRow::default()
		},
		false,
		|_| {},
	)
	.await
	.expect("rebuild");

	let Written: Vec<String> = std::fs::read_dir(Directory.path())
		.expect("read")
		.filter_map(|Each| Each.ok())
		.map(|Each| Each.file_name().to_string_lossy().to_string())
		.collect();

	assert!(
		Output.join("watched.js").exists(),
		"the rebuild did not write under the output directory: {Written:?}"
	);
}

use std::time::Duration;

use clap::{CommandFactory, Parser};
use LibraryRest::{
	CLI::{Parser::Root, Run},
	Compiler,
	Configuration,
};
