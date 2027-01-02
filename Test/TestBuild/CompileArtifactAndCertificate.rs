//! # Test::TestBuild::CompileArtifactAndCertificate: full build-time import emits JavaScript, manifest provenance, content-addressed artifact and a verifiable certificate
//!
//! The full build-time import emits JavaScript, the manifest provenance, the
//! content-addressed artifact and a verifiable canonical certificate.

use LibraryRest::Test::Build::{Artifact, Check, Program, Run};

use super::Support;

#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	let Upstream = Support::Synthetic_Upstream(Root);

	let Target = Root.join("Target");

	let Dependency = Upstream.to_string_lossy().into_owned();

	let Target_Text = Target.to_string_lossy().into_owned();

	let Selected = vec!["vs/x/test".to_string()];

	// A pre-existing product module must survive untouched.
	Support::Write(&Target, "out/vs/base/common/product.js", "product\n");

	let Summary = Run::Fn_With(
		&Target_Text,
		&Dependency,
		"out",
		"src",
		&Support::Config(),
		&Selected,
	)
	.expect("build-time test import");

	assert_eq!(Summary.Tests, 1);

	assert_eq!(Summary.Helpers, 1);

	assert_eq!(Summary.Compiled, 2);

	assert_eq!(Summary.Modules, 1);

	assert!(Summary.Harness >= 11);

	assert_eq!(
		std::fs::read_to_string(Target.join("out/vs/base/common/product.js"))
			.expect("product file"),
		"product\n",
		"the test stage never touches a product module"
	);

	let Test_Output = Target.join("out/vs/x/test/common/a.test.js");

	assert!(Test_Output.is_file(), "test module is emitted as JavaScript");

	assert!(
		Target.join("out/vs/x/test/common/a.test.js.map").is_file(),
		"test module has a source map"
	);

	assert!(Target.join("out/vs/x/test/common/helper.js").is_file());

	assert!(
		!Target.join("out/vs/x/test/common/skip.integrationTest.js").exists(),
		"integration tests are not part of the unit stage"
	);

	assert!(
		!Target.join("out/vs/x/test/common/fixtures/widget.js").exists(),
		"a fixture .tsx is carried verbatim"
	);

	assert_eq!(
		std::fs::read_to_string(
			Target.join("out/vs/x/test/common/fixtures/widget.tsx")
		)
		.expect("carried fixture"),
		"export const Widget = () => <div />;\n"
	);

	let Compiled =
		std::fs::read_to_string(&Test_Output).expect("compiled test");

	assert!(
		Compiled.contains("_LOAD_CSS_WORKER"),
		"CSS import is rewritten by the shared Realize pass: {Compiled}"
	);

	assert!(
		!Compiled.contains("import './a.css'"),
		"the bare CSS import is gone"
	);

	assert!(
		Compiled.contains("__LAND_STATIC_BLOCK_SELF_REF__"),
		"static block self-reference is rewritten"
	);

	assert!(
		!Compiled.contains("__LAND_PAYLOAD__"),
		"no product payload is injected into tests"
	);

	let Helper_Compiled =
		std::fs::read_to_string(Target.join("out/vs/x/test/common/helper.js"))
			.expect("compiled helper");

	assert!(
		!Helper_Compiled.contains(": number"),
		"types are stripped at build time: {Helper_Compiled}"
	);

	assert!(
		!Compiled.contains(": number"),
		"the test module has no TypeScript annotation: {Compiled}"
	);

	// Manifest: schema 2, per-module provenance, additive build block.
	let Manifest: serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Target.join("out/vs/land-test/manifest.json"))
			.expect("manifest"),
	)
	.expect("manifest json");

	assert_eq!(Manifest["schema"], 2);

	let Manifest_Modules =
		Manifest["modules"].as_array().expect("manifest modules");

	assert_eq!(Manifest_Modules.len(), 1);

	let Module = &Manifest_Modules[0];

	assert_eq!(Module["module"], "vs/x/test/common/a.test");

	assert_eq!(Module["output"], "vs/x/test/common/a.test.js");

	assert_eq!(Module["provenance"]["map"], true);

	assert_eq!(
		Module["provenance"]["sourceSHA256"],
		Hosted::Digest::Bytes::Fn(
			&std::fs::read(Upstream.join("src/vs/x/test/common/a.test.ts"))
				.unwrap()
		)
	);

	assert_eq!(
		Module["provenance"]["outputSHA256"],
		Hosted::Digest::Bytes::Fn(&std::fs::read(&Test_Output).unwrap())
	);

	assert_eq!(Manifest["build"]["program"], Program::ID);

	assert_eq!(Manifest["build"]["schema"], Program::Schema);

	assert_eq!(Manifest["build"]["digest"], Summary.Artifact_Digest.as_str());

	assert_eq!(Manifest["build"]["artifact"], Program::Artifact_Relative_Out);

	assert_eq!(
		Manifest["build"]["certificate"],
		Program::Certificate_Relative_Out
	);

	// Artifact: content-addressed, sorted, JavaScript-only modules.
	let Artifact_At = Target.join(Program::Artifact_Relative_Target);

	let Artifact: serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(&Artifact_At).expect("artifact"),
	)
	.expect("artifact json");

	assert_eq!(Artifact["schema"], Program::Schema);

	assert_eq!(Artifact["program"], Program::ID);

	assert_eq!(Artifact["summary"]["tests"], 1);

	assert_eq!(Artifact["summary"]["helpers"], 1);

	let Artifact_Modules =
		Artifact["modules"].as_array().expect("artifact modules");

	assert_eq!(Artifact_Modules.len(), 2);

	let Outputs: Vec<&str> = Artifact_Modules
		.iter()
		.map(|Each| Each["output"].as_str().expect("output"))
		.collect();

	assert_eq!(
		Outputs,
		vec!["vs/x/test/common/a.test.js", "vs/x/test/common/helper.js"],
		"modules are sorted by output"
	);

	for Each in Artifact_Modules {
		let Output = Each["output"].as_str().expect("output");

		assert!(
			Output.ends_with(".js")
				|| Output.ends_with(".mjs")
				|| Output.ends_with(".cjs"),
			"module output is JavaScript: {Output}"
		);

		assert_eq!(Each["map"], true, "{Output} has a map");

		assert_eq!(Each["format"], "preserve");

		assert_eq!(
			Each["outputSHA256"],
			Hosted::Digest::Bytes::Fn(
				&std::fs::read(Target.join("out").join(Output)).unwrap()
			)
		);
	}

	assert!(
		Artifact["fixtures"]
			.as_array()
			.expect("fixtures")
			.iter()
			.any(|Each| Each["path"] == "vs/x/test/common/a.css"),
		"carried CSS is a fixture"
	);

	assert!(
		Artifact["harness"]
			.as_array()
			.expect("harness")
			.iter()
			.any(|Each| Each["name"] == "vendor/mocha.js"),
		"harness assets are hashed"
	);

	// Certificate: canonical Land.Certificate/1, BuildOnly, verifies and passes
	// generator-aware freshness against the real input roots and staged
	// outputs.
	let Certificate_At = Target.join(Program::Certificate_Relative_Target);

	assert!(Certificate_At.is_file());

	let Certificate = Hosted::Certificate::Read(
		&Target,
		Program::Certificate_Relative_Target,
	)
	.expect("certificate parses");

	assert!(Hosted::Certificate::Verify(&Certificate).is_empty());

	let Source = Upstream.join("src");

	let Source_Text = Source.to_string_lossy().into_owned();

	let Fresh = Artifact::Verify_Freshness(
		&Certificate,
		&Target_Text,
		&Source_Text,
		&LibraryRest::Test::Stage::Harness::Source(),
		&Summary.Config_Digest,
		&Summary.Defines_Digest,
	);

	assert!(Fresh.is_empty(), "{Fresh:?}");

	assert_eq!(Certificate.Schema, "Land.Certificate/1");

	assert_eq!(Certificate.Domain, "Rest.TestBuild");

	assert_eq!(Certificate.Generator, "Rest Test::Build");

	assert_eq!(Certificate.Policy, "BuildOnly");

	assert_eq!(Certificate.Key, Certificate.Input);

	assert!(Certificate.Dependencies.is_empty());

	assert_eq!(
		Certificate.Metadata["artifactDigest"],
		serde_json::json!(Summary.Artifact_Digest.clone())
	);

	assert_eq!(Certificate.Metadata["tests"], serde_json::json!(1));

	assert_eq!(Certificate.Metadata["helpers"], serde_json::json!(1));

	assert!(
		Certificate.Invariants.iter().all(|Each| Each.Ok),
		"every invariant holds"
	);

	assert!(
		Certificate
			.Outputs
			.iter()
			.any(|Each| Each.Path == "out/vs/x/test/common/a.test.js")
	);

	assert!(
		Certificate
			.Outputs
			.iter()
			.all(|Each| !Each.Path.contains("product.js")),
		"the product module is not claimed as a test output"
	);

	assert_eq!(
		Summary.Certificate_Digest,
		Hosted::Digest::Bytes::Fn(
			&std::fs::read(&Certificate_At).expect("certificate bytes")
		)
	);

	// Read-only check agrees.
	let Checked = Check::Fn(&Target_Text).expect("check");

	assert!(Checked.Problems.is_empty(), "{:?}", Checked.Problems);

	assert_eq!(Checked.Modules, 1);

	assert_eq!(Checked.Helpers, 1);

	assert_eq!(Checked.Artifact_Digest, Summary.Artifact_Digest);

	// Runtime companion is staged and listed.
	assert!(Target.join("test-runtime.json").is_file());

	assert_eq!(Summary.Fixtures, 8);

	// The parallel artifact hashing must be worker-count independent: repeat
	// the identical build inside one-worker and four-worker Hosted pools and
	// require byte-identical artifact and certificate files.
	let Artifact_Bytes = std::fs::read(&Artifact_At).expect("artifact bytes");

	let Certificate_Bytes =
		std::fs::read(&Certificate_At).expect("certificate bytes");

	for Workers in [1usize, 4] {
		let Pool = Hosted::Execution::Rayon::Build(Workers, 2 * 1024 * 1024)
			.expect("worker pool");

		let Again = Hosted::Execution::Rayon::Install(Some(&Pool), || {
			Run::Fn_With(
				&Target_Text,
				&Dependency,
				"out",
				"src",
				&Support::Config(),
				&Selected,
			)
		})
		.expect("repeat build-time test import");

		assert_eq!(
			Again.Artifact_Digest, Summary.Artifact_Digest,
			"artifact digest repeats with {Workers} workers"
		);

		assert_eq!(
			std::fs::read(&Artifact_At).expect("artifact bytes"),
			Artifact_Bytes,
			"artifact bytes repeat with {Workers} workers"
		);

		assert_eq!(
			std::fs::read(&Certificate_At).expect("certificate bytes"),
			Certificate_Bytes,
			"certificate bytes repeat with {Workers} workers"
		);
	}
}
