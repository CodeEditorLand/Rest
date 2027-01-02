//! # Test::Watch::WatchIsListedInHelp: a verb the parser does not name cannot be invoked: `--help` is the whole contract for what a person may ask for

/// A verb the parser does not name cannot be invoked: `--help` is the whole
/// contract for what a person may ask for.
#[test]
pub fn Fn() {
	let Surface = Root::ParserRootRow::command();

	let Listed: Vec<String> = Surface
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

use std::time::Duration;

use clap::{CommandFactory, Parser};
use LibraryRest::{
	CLI::{Parser::Root, Run},
	Compiler,
	Configuration,
};
