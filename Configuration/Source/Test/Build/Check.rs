//! # Test::Build::Check: read-only verification of the built test artifact
//!
//! ## Contract
//!
//! - `Report { Problems, Modules, Helpers, Fixtures, Harness, Artifact_Digest
//!   }`: deterministic verification findings (empty means the built artifact is
//!   internally consistent and fresh), the counts read from the artifact, and
//!   its content address.
//! - `Fn(<Target>) -> anyhow::Result<Report>`: reads
//!   `<Target>/out/vs/land-test/test-build.certificate.json`, verifies it
//!   structurally (`Hosted::Certificate::Verify`: structure, key fold,
//!   invariants) and freshness-checks every `BuildOnly` output row below
//!   `<Target>` through `Hosted::Certificate::Fresh_With`. Input rows are
//!   generator-owned and live outside `<Target>` (upstream `src/`, the harness
//!   source directory, in-memory config sections), so a read-only check on
//!   `<Target>` alone self-attests them; the build-time
//!   `Artifact::Verify_Freshness` re-hashes the real files. It then reads
//!   `<Target>/out/vs/land-test/test-build.json`, recomputes its
//!   `artifactDigest` from the canonical JSON without that field, and checks
//!   that it equals both the recorded value and the certificate metadata;
//!   re-hashes every listed module, map, fixture and harness asset against the
//!   recorded SHA-256/byte length; verifies every module output is JavaScript
//!   (`.js`/`.mjs`/`.cjs`) so no runtime TypeScript transpilation is required;
//!   reads `manifest.json` (schema 2) and checks its module count and each
//!   module's `provenance.outputSHA256` against the artifact.
//! - `MUST` be read-only: it never writes, repairs or deletes any file
//!   (mechanism: only `std::fs::read*` calls).
//! - `MUST NOT` trust committed bytes: every digest is recomputed from disk; a
//!   mismatch is reported as a problem, never ignored.
//!
//! ## Limits
//!
//! - Input rows (upstream source, harness source, in-memory config sections)
//!   are not reachable from `<Target>` alone; `Check` self-attests them, while
//!   `Artifact::Verify_Freshness` re-hashes them at build time. `Check`
//!   verifies the artifact's own digest and every staged output, not the
//!   upstream checkout.
//! - A missing certificate or malformed JSON is an `Err`; consistency problems
//!   inside a readable artifact are returned in `Report.Problems`.

use std::collections::BTreeMap;

/// Read-only verification outcome.
pub struct Report {

	/// Deterministic findings; empty means verified.
	pub Problems:Vec<String>,

	/// Runnable test modules listed by the artifact.
	pub Modules:usize,

	/// Compiled helper modules listed by the artifact.
	pub Helpers:usize,

	/// Carried fixture files listed by the artifact.
	pub Fixtures:usize,

	/// Staged harness assets listed by the artifact.
	pub Harness:usize,

	/// Runnable extension-host test modules listed by the artifact.
	pub Extension_Modules:usize,

	/// Compiled/generated extension-host helper modules listed by the
	/// artifact.
	pub Extension_Helpers:usize,

	/// The artifact's recomputed content address.
	pub Artifact_Digest:String,
}

/// Verify the built test artifact below `<Target>` without writing anything.
pub fn Fn(Target:&str) -> anyhow::Result<Report> {

	let Root = std::path::Path::new(Target);

	let mut Problems:Vec<String> = Vec::new();

	let Certificate = Hosted::Certificate::Read(
		Root,

		super::Program::Certificate_Relative_Target,
	)
	.map_err(|Cause| anyhow::anyhow!("test build check: {Cause}"))?;

	// Structural verification plus canonical output freshness below `<Target>`.
	// Input rows (`Glob`/`Section` with no `BuildOnly` policy) are recorded
	// against the upstream source root, harness source directory and in-memory
	// config digests, none of which are reachable from `<Target>` alone; they
	// are self-attested here; their digests are bound into the certificate key
	// and metadata, and the artifact digest is checked against that metadata
	// below. Every `File` output row still falls through to the canonical
	// verifier.
	let mut Found = Hosted::Certificate::Verify(&Certificate);

	Found.extend(Hosted::Certificate::Fresh_With(
		&Certificate,

		Root,

		|Row, _Root| {
			match Row.Kind.as_str() {
				"Glob" | "Section" if Row.Policy.is_empty() => {
					Some(Ok((Row.SHA256.clone(), Row.Bytes)))
				},

				_ => None,
			}
		},
	));

	for Each in Found {
		Problems.push(format!("{}: {}: {}", Each.Code, Each.Path, Each.Detail));
	}

	let Artifact_At = Root.join(super::Program::Artifact_Relative_Target);

	let Artifact_Text =
		std::fs::read_to_string(&Artifact_At).map_err(|Cause| {
			anyhow::anyhow!(
				"test build check: cannot read {}: {Cause}",

				Artifact_At.display()
			)
		})?;

	let Artifact:serde_json::Value = serde_json::from_str(&Artifact_Text)
		.map_err(|Cause| {
			anyhow::anyhow!("test build check: artifact: {Cause}")
		})?;

	if Artifact["schema"].as_u64() != Some(super::Program::Schema as u64) {
		Problems.push(String::from("artifact: schema mismatch"));
	}

	if Artifact["program"].as_str() != Some(super::Program::ID) {
		Problems.push(String::from("artifact: program id mismatch"));
	}

	if Artifact["version"].as_str() != Some(super::Program::Version) {
		Problems.push(String::from("artifact: version mismatch"));
	}

	let Recorded_Digest =
		Artifact["artifactDigest"].as_str().unwrap_or("").to_string();

	let Recomputed_Digest = {
		let mut Without = Artifact.clone();

		if let Some(Object) = Without.as_object_mut() {
			Object.remove("artifactDigest");
		}

		let Canonical = serde_json::to_string(&Without)
			.map_err(|Cause| anyhow::anyhow!("test build check: {Cause}"))?;

		Hosted::Digest::Bytes::Fn(Canonical.as_bytes())
	};

	if Recomputed_Digest != Recorded_Digest {
		Problems.push(format!(
			"artifact: artifactDigest is {Recorded_Digest}, recomputed \
			 {Recomputed_Digest}"
		));
	}

	match Certificate
		.Metadata
		.get("artifactDigest")
		.and_then(|Each| Each.as_str())

	{
		Some(Each) if Each == Recomputed_Digest => {},

		_ => {
			Problems.push(String::from(
				"artifact: certificate metadata artifactDigest does not match",
			));
		},
	}

	let Out = Root.join("out");

	let mut Modules_Count = 0usize;

	let mut Helpers_Count = 0usize;

	let mut Module_Output_SHA:BTreeMap<String, String> = BTreeMap::new();

	if let Some(Modules) = Artifact["modules"].as_array() {
		for Each in Modules {
			let Kind = Each["kind"].as_str().unwrap_or("");

			let Output = Each["output"].as_str().unwrap_or("");

			let Output_SHA = Each["outputSHA256"].as_str().unwrap_or("");

			let Output_Bytes = Each["outputBytes"].as_u64().unwrap_or(0);

			if Kind == "test" {
				Modules_Count += 1;
			} else {
				Helpers_Count += 1;
			}

			if let Some(Module) = Each["module"].as_str() {
				Module_Output_SHA
					.insert(Module.to_string(), Output_SHA.to_string());
			}

			let Extension = std::path::Path::new(Output)
				.extension()
				.and_then(|Each| Each.to_str())
				.unwrap_or("");

			if !matches!(Extension, "js" | "mjs" | "cjs") {
				Problems.push(format!(
					"module `{Output}`: output is not JavaScript (runtime \
					 transpilation would be required)"
				));
			}

			match std::fs::read(Out.join(Output)) {
				Ok(Bytes) => {
					if Hosted::Digest::Bytes::Fn(&Bytes) != Output_SHA {
						Problems.push(format!(
							"module `{Output}`: output digest mismatch"
						));
					}

					if Bytes.len() as u64 != Output_Bytes {
						Problems.push(format!(
							"module `{Output}`: output byte length mismatch"
						));
					}
				},

				Err(Why) => {
					Problems.push(format!(
						"module `{Output}`: cannot read output: {Why}"
					));
				},
			}

			let Map = Each["map"].as_bool().unwrap_or(false);

			let Format = Each["format"].as_str().unwrap_or("");

			if Format != "verbatim" && !Map {
				Problems.push(format!(
					"module `{Output}`: compiled module has no source map"
				));
			}

			if Map {
				let Map_At = Out.join(format!("{Output}.map"));

				match std::fs::read(&Map_At) {
					Ok(Bytes) => {
						if Hosted::Digest::Bytes::Fn(&Bytes)

							!= Each["mapSHA256"].as_str().unwrap_or("")

						{
							Problems.push(format!(
								"module `{Output}`: map digest mismatch"
							));
						}
					},

					Err(Why) => {
						Problems.push(format!(
							"module `{Output}`: cannot read map: {Why}"
						));
					},
				}
			}
		}
	} else {
		Problems.push(String::from("artifact: no modules array"));
	}

	let mut Fixtures_Count = 0usize;

	if let Some(Fixtures) = Artifact["fixtures"].as_array() {
		for Each in Fixtures {
			Fixtures_Count += 1;

			let Path = Each["path"].as_str().unwrap_or("");

			match std::fs::read(Out.join(Path)) {
				Ok(Bytes) => {
					if Hosted::Digest::Bytes::Fn(&Bytes)

						!= Each["sha256"].as_str().unwrap_or("")

					{
						Problems
							.push(format!("fixture `{Path}`: digest mismatch"));
					}
				},

				Err(Why) => {
					Problems
						.push(format!("fixture `{Path}`: cannot read: {Why}"));
				},
			}
		}
	} else {
		Problems.push(String::from("artifact: no fixtures array"));
	}

	let mut Harness_Count = 0usize;

	if let Some(Harness) = Artifact["harness"].as_array() {
		for Each in Harness {
			Harness_Count += 1;

			let Name = Each["name"].as_str().unwrap_or("");

			let At = Out.join("vs/land-test").join(Name);

			match std::fs::read(&At) {
				Ok(Bytes) => {
					if Hosted::Digest::Bytes::Fn(&Bytes)

						!= Each["sha256"].as_str().unwrap_or("")

					{
						Problems
							.push(format!("harness `{Name}`: digest mismatch"));
					}
				},

				Err(Why) => {
					Problems
						.push(format!("harness `{Name}`: cannot read: {Why}"));
				},
			}
		}
	} else {
		Problems.push(String::from("artifact: no harness array"));
	}

	let mut Extension_Modules_Count = 0usize;

	let mut Extension_Helpers_Count = 0usize;

	let mut Extension_Output_SHA:BTreeMap<String, String> = BTreeMap::new();

	if let Some(Modules) = Artifact["extensions"]["modules"].as_array() {
		for Each in Modules {
			let Kind = Each["kind"].as_str().unwrap_or("");

			if Kind == "test" {
				Extension_Modules_Count += 1;
			} else {
				Extension_Helpers_Count += 1;
			}

			let Output = Each["output"].as_str().unwrap_or("");

			let Output_SHA = Each["outputSHA256"].as_str().unwrap_or("");

			let Output_Bytes = Each["outputBytes"].as_u64().unwrap_or(0);

			if let Some(Module) = Each["module"].as_str() {
				Extension_Output_SHA
					.insert(Module.to_string(), Output_SHA.to_string());
			}

			let Extension = std::path::Path::new(Output)
				.extension()
				.and_then(|Each| Each.to_str())
				.unwrap_or("");

			if !matches!(Extension, "js" | "mjs" | "cjs") {
				Problems.push(format!(
					"extension module `{Output}`: output is not JavaScript"
				));
			}

			match std::fs::read(Root.join(Output)) {
				Ok(Bytes) => {
					if Hosted::Digest::Bytes::Fn(&Bytes) != Output_SHA {
						Problems.push(format!(
							"extension module `{Output}`: output digest \
							 mismatch"
						));
					}

					if Bytes.len() as u64 != Output_Bytes {
						Problems.push(format!(
							"extension module `{Output}`: output byte length \
							 mismatch"
						));
					}
				},

				Err(Why) => {
					Problems.push(format!(
						"extension module `{Output}`: cannot read output: \
						 {Why}"
					));
				},
			}
		}
	} else {
		Problems.push(String::from("artifact: no extensions.modules array"));
	}

	for Section in ["fixtures", "runner"] {
		if let Some(Files) = Artifact["extensions"][Section].as_array() {
			for Each in Files {
				let Path = Each["path"].as_str().unwrap_or("");

				match std::fs::read(Root.join(Path)) {
					Ok(Bytes) => {
						if Hosted::Digest::Bytes::Fn(&Bytes)

							!= Each["sha256"].as_str().unwrap_or("")

						{
							Problems.push(format!(
								"extension {Section} `{Path}`: digest mismatch"
							));
						}

						if Bytes.len() as u64
							!= Each["bytes"].as_u64().unwrap_or(0)

						{
							Problems.push(format!(
								"extension {Section} `{Path}`: byte length \
								 mismatch"
							));
						}
					},

					Err(Why) => {
						Problems.push(format!(
							"extension {Section} `{Path}`: cannot read: {Why}"
						));
					},
				}
			}
		} else {
			Problems.push(format!("artifact: no extensions.{Section} array"));
		}
	}

	let Manifest_At = Out.join(super::Program::Manifest_Relative_Out);

	match std::fs::read_to_string(&Manifest_At)
		.map_err(|Why| format!("{Why}"))
		.and_then(|Text| {
			serde_json::from_str::<serde_json::Value>(&Text)
				.map_err(|Why| format!("{Why}"))
		}) {
		Ok(Manifest) => {
			if Manifest["schema"].as_u64() != Some(2) {
				Problems.push(String::from("manifest: schema is not 2"));
			}

			let Manifest_Modules =
				Manifest["modules"].as_array().cloned().unwrap_or_default();

			if Manifest_Modules.len() != Modules_Count {
				Problems.push(format!(
					"manifest: {} module(s) listed, artifact has \
					 {Modules_Count}",
					Manifest_Modules.len()
				));
			}

			for Each in &Manifest_Modules {
				let Module = Each["module"].as_str().unwrap_or("");

				let Output = Each["output"].as_str().unwrap_or("");

				let Extension = std::path::Path::new(Output)
					.extension()
					.and_then(|Each| Each.to_str())
					.unwrap_or("");

				if !matches!(Extension, "js" | "mjs" | "cjs") {
					Problems.push(format!(
						"manifest module `{Module}`: output `{Output}` is not \
						 JavaScript"
					));
				}

				match (
					Each["provenance"]["outputSHA256"].as_str(),

					Module_Output_SHA.get(Module),
				) {
					(Some(Recorded), Some(Expected))

						if Recorded == Expected => {},

					_ => {
						Problems.push(format!(
							"manifest module `{Module}`: provenance \
							 outputSHA256 does not match the artifact"
						));
					},
				}
			}

			if Extension_Modules_Count > 0 || Extension_Helpers_Count > 0 {
				match Manifest.get("extensions") {
					Some(Extensions_Block) => {
						let Manifest_Extension_Modules =
							Extensions_Block["modules"]
								.as_array()
								.cloned()
								.unwrap_or_default();

						if Manifest_Extension_Modules.len()

							!= Extension_Modules_Count
						{
							Problems.push(format!(
								"manifest: {} extension module(s) listed, \
								 artifact has {Extension_Modules_Count}",
								Manifest_Extension_Modules.len()
							));
						}

						for Each in &Manifest_Extension_Modules {
							let Module = Each["module"].as_str().unwrap_or("");

							match (
								Each["provenance"]["outputSHA256"].as_str(),

								Extension_Output_SHA.get(Module),
							) {
								(Some(Recorded), Some(Expected))

									if Recorded == Expected => {},

								_ => {
									Problems.push(format!(
										"manifest extension module `{Module}`: \
										 provenance outputSHA256 does not match \
										 the artifact"
									));
								},
							}
						}
					},

					None => {
						Problems.push(String::from(
							"manifest: extension modules exist but no \
							 extensions block is listed",
						));
					},
				}
			}
		},

		Err(Cause) => {
			Problems.push(format!("manifest: cannot read/parse: {Cause}"));
		},
	}

	Problems.sort();

	Problems.dedup();

	Ok(Report {
		Artifact_Digest:Recomputed_Digest,
		Extension_Helpers:Extension_Helpers_Count,
		Extension_Modules:Extension_Modules_Count,
		Fixtures:Fixtures_Count,
		Harness:Harness_Count,
		Helpers:Helpers_Count,
		Modules:Modules_Count,
		Problems,
	})
}
