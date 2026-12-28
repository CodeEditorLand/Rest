//! Test import/compile/run is opt-in: the Rest stage is behind the
//! off-by-default `TestStage` feature and the `LandTestMode` runtime gate, and
//! Maintain's test axis is the same feature gate.

use std::path::Path;

#[test]
pub fn Fn() {

	// The runtime gate parser: only explicit truthy values enable staging.
	for On in ["1", "on", "true", "yes", " TRUE "] {
		assert!(
			LibraryRest::Test::Gate::Enabled::Parse(On),

			"`{On}` enables test staging"
		);
	}

	for Off in ["", "0", "off", "false", "no", "enabled"] {
		assert!(
			!LibraryRest::Test::Gate::Enabled::Parse(Off),

			"`{Off}` keeps test staging off"
		);
	}

	let Crate = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Library =
		std::fs::read_to_string(Crate.join("Configuration/Source/Library.rs"))
			.expect("Library.rs");

	assert!(
		Library.contains("#[cfg(feature = \"TestStage\")]")
			&& Library.contains("pub mod Test;"),

		"the whole Test module is compiled only with TestStage"
	);

	let Server = std::fs::read_to_string(
		Crate.join("Configuration/Source/Server/Run/Fn.rs"),
	)
	.expect("Server/Run/Fn.rs");

	assert!(
		Server.contains("#[cfg(feature = \"TestStage\")]"),

		"the stage call site is feature-gated"
	);

	assert!(
		Server.contains("Test::Stage::Run::Fn"),

		"the gated call site is the test stage"
	);

	assert!(
		Server.contains("LandTestMode is set but this Rest binary was built")
			&& Server.contains("TestStage feature"),

		"a default binary refuses an ambient LandTestMode instead of staging"
	);

	let Cargo = std::fs::read_to_string(Crate.join("Cargo.toml"))
		.expect("Rest Cargo.toml");

	assert!(
		Cargo.contains("TestStage = []"),

		"TestStage is an empty, off-by-default feature"
	);

	assert!(
		Cargo.contains("required-features = [\"TestStage\"]")
			|| Cargo.contains("required-features=[\"TestStage\"]"),

		"the TestBuild test target requires the feature"
	);

	// Maintain's axis: the same feature gate and default-off contract.
	let Maintain = std::fs::read_to_string(Crate.join(
		"../Maintain/Configuration/Source/Build/Driver/CLI/Environment/Test_Build.rs",
	))
	.expect("Maintain Test_Build.rs");

	assert!(
		Maintain.contains("cfg!(feature = \"TestStage\")"),

		"Maintain's axis is compiled behind the TestStage feature"
	);

	assert!(
		Maintain.contains("LandTestMode: this Maintain binary was built")
			&& Maintain.contains("TestStage feature"),

		"a default Maintain refuses an ambient LandTestMode"
	);

	// The product build never invokes Script/Test from a lifecycle hook.
	let Package:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Crate.join("../../package.json"))
			.expect("root package.json"),
	)
	.expect("package json");

	for Hook in [
		"preinstall",

		"install",

		"postinstall",

		"prepare",

		"prepack",

		"postpack",

		"prepublishOnly",
	] {
		let Command = Package["scripts"][Hook].as_str().unwrap_or("");

		assert!(
			!Command.contains("Script/Test")
				&& !Command.contains("LandTestMode"),

			"lifecycle hook `{Hook}` must not run upstream tests: {Command}"
		);
	}
}
