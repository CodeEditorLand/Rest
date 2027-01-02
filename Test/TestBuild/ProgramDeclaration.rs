//! # Test::TestBuild::ProgramDeclaration: element-local test program declarations agree with the Rest build constants
//!
//! The element-local test program declarations agree with the Rest build
//! constants.

use std::path::Path;

#[test]
pub fn Fn() {
	LibraryRest::Test::Build::Program::Validate()
		.expect("Rest program declaration validates");

	let Declaration = LibraryRest::Test::Build::Program::JSON()
		.expect("Rest declaration parses");

	assert_eq!(Declaration["schema"], "land.test.program.v1");

	assert_eq!(Declaration["element"], "Rest");

	let Programs = Declaration["programs"].as_array().expect("programs");

	let Program = Programs
		.iter()
		.find(|Each| {
			Each["id"].as_str() == Some(LibraryRest::Test::Build::Program::ID)
		})
		.expect("Rest build program");

	assert_eq!(Program["kind"], "build");

	assert_eq!(Program["default"], false);

	assert_eq!(Program["feature"], "TestStage");

	assert_eq!(Program["gate"], "LandTestMode=1");

	assert!(
		Program["command"]
			.as_str()
			.expect("command")
			.contains("--features TestStage"),
		"the build program is feature-gated in its declared command"
	);

	assert!(
		Program["outputs"].as_array().expect("outputs").iter().any(|Each| {
			Each.as_str()
				== Some(
					LibraryRest::Test::Build::Program::Artifact_Relative_Target,
				)
		}),
		"the artifact path is declared"
	);

	// The consuming Elements own their own declarations; they must stay
	// default-off and consume the Rest-built manifest/artifact/runtime.
	let Crate = Path::new(env!("CARGO_MANIFEST_DIR"));

	for (Element, Relative) in [
		("Mountain", "../Mountain/Configuration/Test/Program.json"),
		("Cocoon", "../Cocoon/Configuration/Test/Program.json"),
	] {
		let At = Crate.join(Relative);

		let Text = std::fs::read_to_string(&At).unwrap_or_else(|Why| {
			panic!("{} declaration: {Why}", At.display())
		});

		let Value: serde_json::Value =
			serde_json::from_str(&Text).expect("consumer declaration json");

		assert_eq!(Value["schema"], "land.test.program.v1", "{Element}");

		assert_eq!(Value["element"], Element, "{Element}");

		let Programs = Value["programs"].as_array().expect("consumer programs");

		assert!(!Programs.is_empty(), "{Element} declares programs");

		for Each in Programs {
			assert!(
				Each["id"].as_str().is_some_and(|Each| !Each.is_empty()),
				"{Element} program id"
			);

			assert_eq!(Each["owner"], Element, "{Element} owner");

			assert_eq!(Each["default"], false, "{Element} default-off");

			assert!(
				Each["status"].as_str().is_some_and(|Status| {
					matches!(Status, "owned" | "partial")
				}),
				"{Element} status vocabulary"
			);
		}

		let Consuming: Vec<&serde_json::Value> = Programs
			.iter()
			.filter(|Each| Each.get("consumes").is_some())
			.collect();

		assert!(
			!Consuming.is_empty(),
			"{Element} must declare at least one program that consumes \
			 the Rest-built artifact"
		);

		for Each in Consuming {
			assert_eq!(
				Each["consumes"]["manifest"],
				"out/vs/land-test/manifest.json"
			);

			assert_eq!(
				Each["consumes"]["artifact"],
				"out/vs/land-test/test-build.json"
			);

			assert_eq!(Each["consumes"]["runtime"], "test-runtime.json");

			assert_eq!(Each["consumes"]["schema"]["manifest"], 2);

			assert_eq!(Each["consumes"]["schema"]["artifact"], 1);

			assert_eq!(Each["consumes"]["schema"]["runtime"], 1);
		}
	}
}
