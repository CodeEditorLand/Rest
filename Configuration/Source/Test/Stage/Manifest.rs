//! # Test::Stage::Manifest: inventory the staged upstream test modules
//!
//! ## Contract
//!
//! - `Fn(<Out>, <Source>, <Roots>, <Selector>, <Report>, <Harness>,
//!   <Unavailable>) -> anyhow::Result<usize>`: derives the manifest from the
//!   compile report (`Report.Compiled`), keeping only `Test` entries
//!   (`*.test.ts` modules that actually compiled), verifies each output exists
//!   under `<Out>`, reads the upstream source under `<Source>` to classify its
//!   layer, host eligibility and direct requirements
//!   (`Test::Stage::Classify::Fn`), and writes
//!   `<Out>/vs/land-test/manifest.json` as pretty JSON: `{schema:2,
//!   generator:"Rest Test::Stage", selector, roots, harness, summary,
//!   modules:[{module, kind:"test", layer, source, output, compiled, status,
//!   bytes, host:{node,browser,electron,electronOnly},
//!   requirements:{nodeBuiltin,electron,sinon,sinonTest,css,fileAccess,
//!   fixture}, runtime:{available,reason?}}]}`. `runtime.available` is false
//!   with a reason when the test-only package the module needs was not staged
//!   (`Stage::Runtime::Report::Unavailable`). Returns the module count.
//! - `MUST` sort modules by module id byte-wise and de-duplicate them, so the
//!   manifest is deterministic across runs, hosts and root order (mechanism:
//!   `BTreeMap` keyed by module id).
//! - `MUST NOT` list a module that did not compile: the manifest is a
//!   projection of `Report.Compiled`, not a fresh wishful walk of the source
//!   roots. A missing compiled output is an `Err` naming the module.
//! - Refuses a missing source file, a missing compiled output or a manifest
//!   write failure as `Err`.
//!
//! ## Limits
//!
//! - Lists unit test modules only (`*.test.ts`); helper modules compiled into
//!   the tree are counted in `summary.helpers` but are not runnable entries.
//! - `*.integrationTest.*` files are not compiled by the unit stage and are not
//!   listed here; they belong to a later, separate suite.
//! - Host eligibility and requirements are direct-source flags (see
//!   `Test::Stage::Classify`), not transitive dependency resolution.
//!
//! Because: the bridge's `inventory()` and the driver read one list of what
//! was actually staged, written by the same stage that compiled it.

use std::collections::BTreeMap;

/// Writes `vs/land-test/manifest.json` and returns the module count.
pub fn Fn(
	Out:&str,

	Source:&str,

	Roots:&[String],

	Selector:&str,

	Report:&super::Compile::Report,

	Harness:&[&str],

	Unavailable:&std::collections::BTreeMap<String, String>,
) -> anyhow::Result<usize> {
	let mut Modules:BTreeMap<String, serde_json::Value> = BTreeMap::new();

	let mut Layers:BTreeMap<String, usize> = BTreeMap::new();

	let mut Node_Count = 0usize;

	let mut Browser_Count = 0usize;

	let mut Electron_Count = 0usize;

	let mut Electron_Only_Count = 0usize;

	for Each in &Report.Compiled {
		if !Each.Test {
			continue;
		}

		let Some(Module) = Each.Module.as_ref() else {
			continue;
		};

		let Source_Path = std::path::Path::new(Source).join(&Each.Source);

		let Text = std::fs::read_to_string(&Source_Path).map_err(|Cause| {
			anyhow::anyhow!(
				"test manifest: cannot read source {}: {Cause}",
				Source_Path.display()
			)
		})?;

		let Output_Path = std::path::Path::new(Out).join(&Each.Output);

		let Metadata = std::fs::metadata(&Output_Path).map_err(|Cause| {
			anyhow::anyhow!(
				"test manifest: compiled output missing at {}: {Cause}",
				Output_Path.display()
			)
		})?;

		if !Metadata.is_file() {
			return Err(anyhow::anyhow!(
				"test manifest: compiled output is not a file at {}",
				Output_Path.display()
			));
		}

		let Classification = crate::Test::Stage::Classify::Fn(Module, &Text);

		*Layers.entry(Classification.Layer.to_string()).or_insert(0) += 1;

		if Classification.Host.Node {
			Node_Count += 1;
		}

		if Classification.Host.Browser {
			Browser_Count += 1;
		}

		if Classification.Host.Electron {
			Electron_Count += 1;
		}

		if Classification.Host.Electron_Only {
			Electron_Only_Count += 1;
		}

		Modules.insert(
			Module.clone(),
			serde_json::json!({
				"bytes": Metadata.len(),
				"compiled": true,
				"host": {
					"browser": Classification.Host.Browser,
					"electron": Classification.Host.Electron,
					"electronOnly": Classification.Host.Electron_Only,
					"node": Classification.Host.Node,
				},
				"kind": "test",
				"layer": Classification.Layer,
				"module": Module,
				"output": Each.Output,
				"requirements": {
					"css": Classification.Requirements.Css,
					"electron": Classification.Requirements.Electron,
					"fileAccess": Classification.Requirements.File_Access,
					"fixture": Classification.Requirements.Fixture,
					"nodeBuiltin": Classification.Requirements.Node_Builtin,
					"sinon": Classification.Requirements.Sinon,
					"sinonTest": Classification.Requirements.Sinon_Test,
				},
				"runtime": match Unavailable.get(Module) {
					Some(Reason) => serde_json::json!({
						"available": false,
						"reason": Reason,
					}),
					None => serde_json::json!({ "available": true }),
				},
				"source": Each.Source,
				"status": "compiled",
			}),
		);
	}

	let Modules:Vec<serde_json::Value> = Modules.into_values().collect();

	let Count = Modules.len();

	let Helpers = Report.Compiled.len().saturating_sub(Count);

	let Manifest = serde_json::json!({
		"generator": "Rest Test::Stage",
		"harness": Harness,
		"modules": Modules,
		"roots": Roots,
		"schema": 2,
		"selector": Selector,
		"summary": {
			"browser": Browser_Count,
			"carried": Report.Carried,
			"electron": Electron_Count,
			"electronOnly": Electron_Only_Count,
			"helpers": Helpers,
			"layers": Layers,
			"node": Node_Count,
			"roots": Roots.len(),
			"tests": Count,
		},
	});

	let Dir = std::path::Path::new(Out).join("vs/land-test");

	std::fs::create_dir_all(&Dir)?;

	std::fs::write(
		Dir.join("manifest.json"),
		format!("{}\n", serde_json::to_string_pretty(&Manifest)?),
	)?;

	Ok(Count)
}
