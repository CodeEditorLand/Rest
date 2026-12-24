use std::time::Duration;

use clap::Parser;

use LibraryRest::CLI::Parser::Root as CliRoot;
use LibraryRest::CLI::Run::Build::Watch::Inject;
use LibraryRest::CLI::Run::Build::Watch::Mount;
use LibraryRest::CLI::Run::Build::Watch::Pipeline;
use LibraryRest::CLI::Run::Build::Watch::Reload;
use LibraryRest::CLI::Run::Build::Watch::Root as WatchRoot;
use LibraryRest::Rewrite;

/// The live payload directory overrides the embedded program and clears back.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Payload = Directory
		.path()
		.join("Program")
		.join("Payload")
		.join("WebViewPolyfills.js");

	std::fs::create_dir_all(Payload.parent().expect("parent")).expect("mkdir");

	std::fs::write(&Payload, "console.log('live payload');\n").expect("write");

	let Polyfill = Directory.path().join("Polyfill").join("Telemetry.js");

	std::fs::create_dir_all(Polyfill.parent().expect("parent")).expect("mkdir");

	std::fs::write(&Polyfill, "console.log('live polyfill');\n")
		.expect("write");

	let Previous = std::env::var("RestPayloadDir").ok();

	// SAFETY: this test is the only writer of the variable in its process.
	unsafe {
		std::env::set_var("RestPayloadDir", Directory.path());
	}

	let Entries = Rewrite::Shapes::Payload::Live::Entries::Fn();

	assert_eq!(
		Entries
			.iter()
			.find(|Each| Each.Name == "WebViewPolyfills")
			.expect("entry exists")
			.Program
			.as_ref(),
		"console.log('live payload');\n",
		"the live file is used"
	);

	assert_eq!(
		Entries
			.iter()
			.find(|Each| Each.Name == "PolyfillTelemetry")
			.expect("polyfill entry exists")
			.Program
			.as_ref(),
		"console.log('live polyfill');\n",
		"the live polyfill bundle is read from the payload dir"
	);

	match &Previous {
		Some(Value) => unsafe { std::env::set_var("RestPayloadDir", Value) },

		None => unsafe { std::env::remove_var("RestPayloadDir") },
	}

	let Embedded = Rewrite::Shapes::Payload::Live::Entries::Fn();

	assert!(
		Embedded
			.iter()
			.find(|Each| Each.Name == "WebViewPolyfills")
			.expect("entry exists")
			.Program
			.as_ref()
			!= "console.log('live payload');\n",
		"the embedded program returns when the live dir is unset"
	);

	assert_eq!(
		Embedded
			.iter()
			.find(|Each| Each.Name == "PolyfillTelemetry")
			.expect("polyfill entry exists")
			.Program
			.as_ref(),
		"",
		"polyfills are not embedded; a missing payload dir leaves them empty"
	);
}
