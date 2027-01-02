//! # Test::WatchLive::LivePayloadDirOverridesTheEmbeddedProgram: the live payload directory overrides the embedded program and clears back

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

	let _Serial = TestSupport::Serial::Fn();

	let Payload_Text = Directory.path().to_string_lossy().to_string();

	let Payload_Guard =
		TestSupport::Environment::Set::Fn("RestPayloadDir", Some(Payload_Text.as_str()));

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

	drop(Payload_Guard);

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
