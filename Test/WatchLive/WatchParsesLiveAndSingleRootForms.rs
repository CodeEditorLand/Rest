//! # Test::WatchLive::WatchParsesLiveAndSingleRootForms: both the live and single-root forms parse

/// Both the live and single-root forms parse.
#[test]
pub fn Fn() {
	let Live = CLIRoot::ParserRootRow::try_parse_from([
		"Rest",
		"Watch",
		"--Live",
		"--Port",
		"0",
		"--Variant",
		"Mountain",
	])
	.expect("`Watch --Live` parses");

	match Live.Verb {
		Some(LibraryRest::CLI::Parser::Verb::ParserVerbEnum::Watch {
			Input,
			Output,
			Live,
			Port,
			Variant,
			..
		}) => {
			assert!(
				Input.is_none() && Output.is_none(),
				"no roots in live mode"
			);

			assert!(Live, "live flag set");

			assert_eq!(Port, Some(0));

			assert_eq!(Variant.as_deref(), Some("Mountain"));
		},

		_ => panic!("expected Watch verb"),
	}

	let Single = CLIRoot::ParserRootRow::try_parse_from([
		"Rest", "Watch", "--Input", "in", "--Output", "out",
	])
	.expect("single-root `Watch` parses");

	match Single.Verb {
		Some(LibraryRest::CLI::Parser::Verb::ParserVerbEnum::Watch {
			Input,
			Output,
			Live,
			..
		}) => {
			assert_eq!(Input.as_deref(), Some("in"));

			assert_eq!(Output.as_deref(), Some("out"));

			assert!(!Live);
		},

		_ => panic!("expected Watch verb"),
	}
}

use std::time::Duration;

use clap::Parser;
use LibraryRest::{
	CLI::{
		Parser::Root as CLIRoot,
		Run::Build::Watch::{
			Inject,
			Mount,
			Pipeline,
			Reload,
			Root as WatchRoot,
		},
	},
	Rewrite,
};
