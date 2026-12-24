use std::time::Duration;

use clap::Parser;

use LibraryRest::CLI::Parser::Root as CliRoot;
use LibraryRest::CLI::Run::Build::Watch::Inject;
use LibraryRest::CLI::Run::Build::Watch::Mount;
use LibraryRest::CLI::Run::Build::Watch::Pipeline;
use LibraryRest::CLI::Run::Build::Watch::Reload;
use LibraryRest::CLI::Run::Build::Watch::Root as WatchRoot;
use LibraryRest::Rewrite;

/// Both the live and single-root forms parse.
#[test]
pub fn Fn() {
	let Live = CliRoot::Struct::try_parse_from([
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
		Some(LibraryRest::CLI::Parser::Verb::Enum::Watch {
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

	let Single = CliRoot::Struct::try_parse_from([
		"Rest", "Watch", "--Input", "in", "--Output", "out",
	])
	.expect("single-root `Watch` parses");

	match Single.Verb {
		Some(LibraryRest::CLI::Parser::Verb::Enum::Watch {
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
