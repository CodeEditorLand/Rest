//! # Test::TestBuild::CheckDetectsDrift: read-only check detects output, map, artifact and manifest drift and refuses a missing certificate
//!
//! The read-only check detects output, map, artifact and manifest drift and
//! refuses a missing certificate.

use LibraryRest::Test::Build::{Check, Program, Run};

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

	Run::Fn_With(
		&Target_Text,
		&Dependency,
		"out",
		"src",
		&Support::Config(),
		&Selected,
	)
	.expect("build");

	assert!(Check::Fn(&Target_Text).expect("clean check").Problems.is_empty());

	// A drifted compiled output is reported.
	let Output = Target.join("out/vs/x/test/common/a.test.js");

	let Original = std::fs::read_to_string(&Output).expect("output");

	std::fs::write(&Output, format!("{Original}\n// drift\n"))
		.expect("drift output");

	let Drifted = Check::Fn(&Target_Text).expect("drift check");

	assert!(!Drifted.Problems.is_empty());

	assert!(
		Drifted.Problems.iter().any(|Each| {
			Each.contains("DriftedOutput") || Each.contains("digest mismatch")
		}),
		"{:?}",
		Drifted.Problems
	);

	// Restoring the bytes makes it clean again.
	std::fs::write(&Output, &Original).expect("restore output");

	assert!(Check::Fn(&Target_Text).expect("restored").Problems.is_empty());

	// A missing source map is reported by both the certificate and the check.
	let Map = Target.join("out/vs/x/test/common/a.test.js.map");

	let Map_Bytes = std::fs::read(&Map).expect("map");

	std::fs::remove_file(&Map).expect("remove map");

	let Missing_Map = Check::Fn(&Target_Text).expect("missing map check");

	assert!(!Missing_Map.Problems.is_empty());

	assert!(
		Missing_Map.Problems.iter().any(|Each| Each.contains("map")),
		"{:?}",
		Missing_Map.Problems
	);

	std::fs::write(&Map, &Map_Bytes).expect("restore map");

	assert!(Check::Fn(&Target_Text).expect("restored map").Problems.is_empty());

	// A tampered artifact digest is reported.
	let Artifact_At = Target.join(Program::Artifact_Relative_Target);

	let Artifact_Text =
		std::fs::read_to_string(&Artifact_At).expect("artifact");

	let Tampered = Artifact_Text
		.replace("\"schema\": 1", "\"schema\": 1, \"tampered\": true");

	assert_ne!(Tampered, Artifact_Text);

	std::fs::write(&Artifact_At, &Tampered).expect("tamper artifact");

	let Bad_Artifact =
		Check::Fn(&Target_Text).expect("tampered artifact check");

	assert!(
		Bad_Artifact
			.Problems
			.iter()
			.any(|Each| Each.contains("artifactDigest")),
		"{:?}",
		Bad_Artifact.Problems
	);

	std::fs::write(&Artifact_At, &Artifact_Text).expect("restore artifact");

	assert!(
		Check::Fn(&Target_Text).expect("restored artifact").Problems.is_empty()
	);

	// A tampered manifest provenance is reported.
	let Manifest_At = Target.join("out/vs/land-test/manifest.json");

	let Manifest_Text =
		std::fs::read_to_string(&Manifest_At).expect("manifest");

	let Bad_Manifest = Manifest_Text.replace(
		"\"provenance\": {",
		"\"provenance\": {\n\t\t\t\t\t\"tampered\": true,",
	);

	assert_ne!(Bad_Manifest, Manifest_Text);

	std::fs::write(&Manifest_At, &Bad_Manifest).expect("tamper manifest");

	assert!(
		!Check::Fn(&Target_Text)
			.expect("tampered manifest check")
			.Problems
			.is_empty()
	);

	std::fs::write(&Manifest_At, &Manifest_Text).expect("restore manifest");

	// A missing certificate is refused as an error.
	std::fs::remove_file(Target.join(Program::Certificate_Relative_Target))
		.expect("remove certificate");

	assert!(Check::Fn(&Target_Text).is_err());
}
