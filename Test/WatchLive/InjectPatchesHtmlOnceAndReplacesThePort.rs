use std::time::Duration;

use clap::Parser;

use LibraryRest::CLI::Parser::Root as CliRoot;
use LibraryRest::CLI::Run::Build::Watch::Inject;
use LibraryRest::CLI::Run::Build::Watch::Mount;
use LibraryRest::CLI::Run::Build::Watch::Pipeline;
use LibraryRest::CLI::Run::Build::Watch::Reload;
use LibraryRest::CLI::Run::Build::Watch::Root as WatchRoot;
use LibraryRest::Rewrite;

/// The injected block is added once and a changed port replaces it in place.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Page = Directory.path().join("index.html");

	std::fs::write(&Page, "<html><body><h1>x</h1></body></html>")
		.expect("write");

	assert!(Inject::Fn_File::Fn(&Page, 35729), "first patch changes the file");

	let First = std::fs::read_to_string(&Page).expect("read");

	assert!(
		First.contains(Inject::Contract::Marker_Begin::Const)
			&& First.contains("35729/events")
			&& First.contains("</body>"),
		"the script is injected before the body end: {First}"
	);

	assert!(
		!Inject::Fn_File::Fn(&Page, 35729),
		"a second patch with the same port is a no-op"
	);

	assert!(Inject::Fn_File::Fn(&Page, 40000), "a new port replaces the block");

	let Second = std::fs::read_to_string(&Page).expect("read");

	assert!(
		Second.contains("40000/events") && !Second.contains("35729/events"),
		"the block names the new port only: {Second}"
	);

	assert_eq!(
		Second.matches(Inject::Contract::Marker_Begin::Const).count(),
		1,
		"exactly one marked block remains"
	);
}
