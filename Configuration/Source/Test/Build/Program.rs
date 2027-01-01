//! # Test::Build::Program: the Rest element-local test-build program declaration
//!
//! ## Contract
//!
//! - `Declaration`: the authored element-local program declaration at
//!   `Element/Rest/Configuration/Test/Program.json` (schema
//!   `land.test.program.v1`), embedded at compile time so the declaration and
//!   the build code cannot drift silently.
//! - `ID`, `Schema`, `Version`, `Generator`, `Domain`, `Dir_Under_Out`,
//!   `Artifact_Name`, `Certificate_Name`, `Manifest_Name`,
//!   `Artifact_Relative_Out`, `Certificate_Relative_Out`,
//!   `Manifest_Relative_Out`, `Artifact_Relative_Target`,
//!   `Certificate_Relative_Target`, `Runtime_Relative_Target`, `Regen`: the
//!   single spelling of the Rest build program's identity, artifact names and
//!   regeneration command used by `Test::Build::*`, `Stage::Manifest` and the
//!   tests.
//! - `JSON() -> Result<serde_json::Value, String>`: parses the embedded
//!   declaration.
//! - `Validate() -> Result<(), String>`: checks the declaration's element,
//!   schema, program id/kind/feature/gate and declared outputs against the
//!   constants above; a drifted declaration is refused rather than ignored.
//!
//! ## Limits
//!
//! - The declaration describes the Rest build program only. Mountain and Cocoon
//!   own their execution program declarations in their own
//!   `Configuration/Test/Program.json`; this leaf does not read them.
//! - Only compiled with the off-by-default `TestStage` Cargo feature because
//!   `Test` is feature-gated at the crate root.

/// Stable program id recorded in the artifact, certificate and declaration.
pub const ID: &str = "land.test.build.rest";

/// Artifact schema version (`test-build.json`).
pub const Schema: u32 = 1;

/// Certificate domain version.
pub const Version: &str = "test-build/1";

/// Producer recorded in the artifact and certificate.
pub const Generator: &str = "Rest Test::Build";

/// Certificate domain id.
pub const Domain: &str = "Rest.TestBuild";

/// Declaration schema id shared with the element-local JSON files.
pub const Declaration_Schema: &str = "land.test.program.v1";

/// Directory below `<Out>` that holds the harness, manifest and build artifact.
pub const Dir_Under_Out: &str = "vs/land-test";

/// Artifact file name inside `Dir_Under_Out`.
pub const Artifact_Name: &str = "test-build.json";

/// Certificate file name inside `Dir_Under_Out`.
pub const Certificate_Name: &str = "test-build.certificate.json";

/// Manifest file name inside `Dir_Under_Out`.
pub const Manifest_Name: &str = "manifest.json";

/// Artifact path relative to `<Out>`.
pub const Artifact_Relative_Out: &str = "vs/land-test/test-build.json";

/// Certificate path relative to `<Out>`.
pub const Certificate_Relative_Out: &str =
	"vs/land-test/test-build.certificate.json";

/// Manifest path relative to `<Out>`.
pub const Manifest_Relative_Out: &str = "vs/land-test/manifest.json";

/// Artifact path relative to the staging `<Target>` (the certificate root).
pub const Artifact_Relative_Target: &str = "out/vs/land-test/test-build.json";

/// Certificate path relative to the staging `<Target>` (the certificate root).
pub const Certificate_Relative_Target: &str =
	"out/vs/land-test/test-build.certificate.json";

/// Runtime companion manifest path relative to `<Target>`.
pub const Runtime_Relative_Target: &str = "test-runtime.json";

/// The exact regeneration command recorded on the certificate.
pub const Regen: &str = "cargo build -p Rest --features TestStage; \
	$env:LandTestMode='1'; $env:LandTestRoots='all'; cargo run -p Rest \
	--features TestStage -- Server";

/// The embedded element-local declaration.
pub const Declaration: &str = include_str!("../../../Test/Program.json");

/// Parse the embedded declaration.
pub fn JSON() -> Result<serde_json::Value, String> {
	serde_json::from_str(Declaration)
		.map_err(|Why| format!("test program declaration: {Why}"))
}

/// Validate the declaration against the program constants.
pub fn Validate() -> Result<(), String> {
	let Value = JSON()?;

	if Value["schema"].as_str() != Some(Declaration_Schema) {
		return Err(String::from(
			"test program declaration: schema is not land.test.program.v1",
		));
	}

	if Value["element"].as_str() != Some("Rest") {
		return Err(String::from(
			"test program declaration: element is not Rest",
		));
	}

	let Programs = Value["programs"]
		.as_array()
		.ok_or_else(|| String::from("test program declaration: no programs"))?;

	let Some(Program) =
		Programs.iter().find(|Each| Each["id"].as_str() == Some(ID))
	else {
		return Err(format!(
			"test program declaration: program `{ID}` is missing"
		));
	};

	for (Field, Expected) in [
		("kind", "build"),
		("owner", "Rest"),
		("feature", "TestStage"),
		("gate", "LandTestMode=1"),
		("status", "owned"),
	] {
		if Program[Field].as_str() != Some(Expected) {
			return Err(format!(
				"test program declaration: `{ID}` field `{Field}` is not \
				 `{Expected}`"
			));
		}
	}

	if Program["default"].as_bool() != Some(false) {
		return Err(String::from(
			"test program declaration: the build program must be default-off",
		));
	}

	let Outputs = Program["outputs"]
		.as_array()
		.ok_or_else(|| String::from("test program declaration: no outputs"))?;

	for Expected in [
		Artifact_Relative_Target,
		Certificate_Relative_Target,
		"out/vs/land-test/manifest.json",
		Runtime_Relative_Target,
	] {
		if !Outputs.iter().any(|Each| Each.as_str() == Some(Expected)) {
			return Err(format!(
				"test program declaration: output `{Expected}` is missing"
			));
		}
	}

	if Program["schemas"]["artifact"].as_u64() != Some(Schema as u64) {
		return Err(String::from(
			"test program declaration: artifact schema does not match",
		));
	}

	Ok(())
}
