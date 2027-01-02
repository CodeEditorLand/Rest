//! # Test::Build::Extension::Manifest::Manifest_Value: build the additive extensions block of the staged test manifest
//!
//! ## Contract
//!
//! - `Fn(<Report>, <Unavailable>) -> serde_json::Value`: emits suites with their launch contracts, test rows (`module`, `suite`, `extension`, `source`, `output`, provenance, runtime availability), helper rows, generated rows, carried fixture rows, runner rows, `nodePath`, `schema: 1`, `generator`, `summary` counts and unavailable counts.
//!
//! ## Limits
//!
//! - A missing runner package marks every test row unavailable; a missing per-module test-only package marks that module unavailable; only typed report rows are read.

/// Build the additive `extensions` block of the staged test manifest.
pub fn Fn(
	Report: &Report,

	Unavailable: &BBTreeMap<String, String>,
) -> serde_json::Value {
	let Runner_Reason = Unavailable.get("extension-runner").cloned();

	let mut Modules_JSON: Vec<serde_json::Value> = Vec::new();

	let mut Helpers_JSON: Vec<serde_json::Value> = Vec::new();

	let mut Generated_JSON: Vec<serde_json::Value> = Vec::new();

	let mut Suite_Modules: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	let mut Suite_Tests: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Suite_Helpers: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Unavailable_Count = 0usize;

	for Each in &Report.Modules {
		match Each.Kind {
			"test" => {
				let Module = Each.Module.clone().unwrap_or_default();

				if let Some(Suite) = &Each.Suite {
					Suite_Modules
						.entry(Suite.clone())
						.or_default()
						.push(Module.clone());

					*Suite_Tests.entry(Suite.clone()).or_insert(0) += 1;
				}

				let Reason = Runner_Reason
					.clone()
					.or_else(|| Unavailable.get(&Module).cloned());

				if Reason.is_some() {
					Unavailable_Count += 1;
				}

				Modules_JSON.push(serde_json::json!({
					"bytes": Each.Output_Bytes,
					"compiled": true,
					"extension": Each.Extension,
					"format": Each.Format,
					"kind": "test",
					"module": Module,
					"output": Each.Output,
					"provenance": {
						"map": false,
						"outputSHA256": Each.Output_SHA256,
						"sourceSHA256": Each.Source_SHA256,
					},
					"runtime": match Reason {
						Some(Why) => serde_json::json!({
							"available": false,
							"reason": Why,
						}),
						None => serde_json::json!({ "available": true }),
					},
					"source": Each.Source,
					"status": "compiled",
					"suite": Each.Suite,
				}));
			},

			"helper" => {
				if let Some(Suite) = &Each.Suite {
					*Suite_Helpers.entry(Suite.clone()).or_insert(0) += 1;
				}

				Helpers_JSON.push(serde_json::json!({
					"bytes": Each.Output_Bytes,
					"extension": Each.Extension,
					"format": Each.Format,
					"kind": "helper",
					"output": Each.Output,
					"provenance": {
						"map": false,
						"outputSHA256": Each.Output_SHA256,
						"sourceSHA256": Each.Source_SHA256,
					},
					"source": Each.Source,
					"suite": Each.Suite,
				}));
			},

			_ => {
				Generated_JSON.push(serde_json::json!({
					"bytes": Each.Output_Bytes,
					"extension": Each.Extension,
					"format": Each.Format,
					"kind": "generated",
					"output": Each.Output,
					"provenance": {
						"outputSHA256": Each.Output_SHA256,
					},
				}));
			},
		}
	}

	Modules_JSON.sort_by(|A, B| {
		A["module"]
			.as_str()
			.unwrap_or("")
			.cmp(B["module"].as_str().unwrap_or(""))
	});

	Helpers_JSON.sort_by(|A, B| {
		A["output"]
			.as_str()
			.unwrap_or("")
			.cmp(B["output"].as_str().unwrap_or(""))
	});

	Generated_JSON.sort_by(|A, B| {
		A["output"]
			.as_str()
			.unwrap_or("")
			.cmp(B["output"].as_str().unwrap_or(""))
	});

	let Suites_JSON: Vec<serde_json::Value> = Suites
		.iter()
		.map(|Each| {
			let Source_Root =
				Compile_Of(Each.Compile).map(|C| C.Source).unwrap_or("");

			serde_json::json!({
				"developmentPath": Each.Development_Path,
				"extension": Each.Extension,
				"helpers": Suite_Helpers.get(Each.ID).copied().unwrap_or(0),
				"id": Each.ID,
				"launch": {
					"arguments": Compose_Launch_Arguments(Each),
					"payload": Compose_Web_Payload_Pairs(Each),
					"proposedApi": Resolve_Proposed_API_Grants(Each),
					"workspaceKind": Resolve_Workspace_Kind(Each),
				},
				"modules": Suite_Modules.get(Each.ID).cloned().unwrap_or_default(),
				"sourceRoot": Source_Root,
				"tests": Suite_Tests.get(Each.ID).copied().unwrap_or(0),
				"testsPath": Each.Tests_Path,
				"workspace": Each.Workspace,
			})
		})
		.collect();

	let Fixtures_JSON: Vec<serde_json::Value> = Report
		.Fixtures
		.iter()
		.map(|Each| {
			serde_json::json!({
				"bytes": Each.Bytes,
				"path": Each.Path,
				"sha256": Each.SHA256,
			})
		})
		.collect();

	let Runner_JSON: Vec<serde_json::Value> = Report
		.Runner
		.iter()
		.map(|Each| {
			serde_json::json!({
				"bytes": Each.Bytes,
				"path": Each.Path,
				"sha256": Each.SHA256,
			})
		})
		.collect();

	serde_json::json!({
		"fixtures": Fixtures_JSON,
		"generated": Generated_JSON,
		"generator": "Rest Test::Build::Extension",
		"helpers": Helpers_JSON,
		"modules": Modules_JSON,
		"runner": {
			"entry": "test/integration/electron/testrunner.js",
			"files": Runner_JSON,
			"nodePath": "test-runtime/node_modules",
			"package": "test/package.json",
		},
		"schema": 1,
		"suites": Suites_JSON,
		"summary": {
			"compiled": Report.Compiled(),
			"fixtures": Report.Fixtures.len(),
			"generated": Report.Generated(),
			"helpers": Report.Helpers(),
			"runner": Report.Runner.len(),
			"suites": Suites.len(),
			"tests": Report.Tests(),
			"unavailable": Unavailable_Count,
		},
	})
}

use bbtree::unsync::BBTreeMap;

use super::Compile_Of::Fn as Compile_Of;
use super::super::Catalog::Suites::Const as Suites;
use super::super::Launch::Compose_Launch_Arguments::Fn as Compose_Launch_Arguments;
use super::super::Launch::Compose_Web_Payload_Pairs::Fn as Compose_Web_Payload_Pairs;
use super::super::Launch::Resolve_Proposed_API_Grants::Fn as Resolve_Proposed_API_Grants;
use super::super::Launch::Resolve_Workspace_Kind::Fn as Resolve_Workspace_Kind;
use super::super::Report::Model::Struct as Report;
