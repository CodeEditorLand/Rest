//! # Test::Stage::Manifest: inventory the staged upstream test modules
//!
//! ## Contract
//!
//! - `Render(<Out>, <Source>, <Roots>, <Selector>, <Report>, <Harness>,
//!   <Unavailable>, <Build>) -> anyhow::Result<(String, usize)>`: derives the
//!   manifest from the compile report (`Report.Compiled`), keeping only `Test`
//!   entries (`*.test.ts` modules that actually compiled, plus carried
//!   JavaScript tests), verifies each output exists under `<Out>`, reads the
//!   upstream source under `<Source>` to classify its layer, host eligibility
//!   and direct requirements (`Test::Stage::Classify::Fn`), hashes the source
//!   and emitted bytes and builds the pretty JSON text: `{schema:2,
//!   generator:"Rest Test::Stage", selector, roots, harness, summary,
//!   modules:[{module, kind:"test", layer, source, output, compiled, status,
//!   bytes, host:{node,browser,electron,electronOnly},
//!   requirements:{nodeBuiltin,electron,sinon,sinonTest,css,fileAccess,
//!   fixture}, runtime:{available,reason?}, provenance:{sourceSHA256,
//!   outputSHA256,map}}]}`. When `Build` is `Some`, the top-level additive
//!   `build:{schema,program,artifact,certificate,digest,configDigest,
//!   planDigest}` block is included. Returns the text and module count without
//!   writing. `runtime.available` is false with a reason when the test-only
//!   package the module needs was not staged (`Stage::Runtime::Report::
//!   Unavailable`).
//! - `Render_With(<...same>, <Extensions>)`: the same render with the additive
//!   `extensions` block supplied by `Test::Build::Extension::Manifest_Value`
//!   (extension-host suites, CommonJS test/helper/generated rows, fixtures,
//!   runner closure, per-module provenance and `runtime.available`). `Render`
//!   and `Fn` stay the unit-only entry points with their existing signatures.
//! - `Fn(<...same without Build...>) -> anyhow::Result<usize>`: renders without
//!   a build block and writes `<Out>/vs/land-test/manifest.json` atomically
//!   through `Hosted::File::WriteAtomic::Fn`; returns the module count.
//! - `Fn_With_Build(<...>, <Build>) -> anyhow::Result<(usize, String)>`:
//!   renders with the build block, writes atomically, and returns `(module
//!   count, written text)` so `Test::Build::Artifact::Write` can record the
//!   manifest SHA-256 in the certificate without re-reading the file.
//! - `Fn_With_Build_And_Extensions(<...>, <Build>, <Extensions>)`: renders the
//!   build block and the extension block together, writes atomically and
//!   returns the same `(count, text)` pair.
//! - `MUST` write the manifest atomically and last through
//!   `Hosted::File::WriteAtomic::Fn`, so a reader never observes a half-written
//!   manifest and a failed write leaves no committed file.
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
//! - Lists unit test modules only (`*.test.ts`/carried `*.test.js`); helper
//!   modules compiled into the tree are counted in `summary.helpers` but are
//!   not runnable entries.
//! - `*.integrationTest.*` files are not compiled by the unit stage and are not
//!   listed here; they belong to a later, separate suite.
//! - Host eligibility and requirements are direct-source flags (see
//!   `Test::Stage::Classify`), not transitive dependency resolution.
//! - `provenance` is computed from the files on disk at render time; the
//!   artifact/certificate are the content-addressed authority
//!   (`Test::Build::Check::Fn` cross-checks both).
//!
//! Because: the bridge's `inventory()` and the driver read one list of what
//! was actually staged, written by the same stage that compiled it.

use std::collections::BTreeMap;

/// Additive build provenance block embedded in the manifest.
pub struct Build_Info {

	/// Artifact path relative to `<Out>`.
	pub Artifact:String,

	/// Certificate path relative to `<Out>`.
	pub Certificate:String,

	/// Content address of the artifact (`artifactDigest`).
	pub Digest:String,

	/// Content digest of the test compile config.
	pub Config_Digest:String,

	/// Content digest of the planned selection.
	pub Plan_Digest:String,
}

/// Render the unit manifest text without writing it; returns
/// `(text, module count)`.
pub fn Render(
	Out:&str,

	Source:&str,

	Roots:&[String],

	Selector:&str,

	Report:&super::Compile::Report,

	Harness:&[&str],

	Unavailable:&std::collections::BTreeMap<String, String>,

	Build:Option<&Build_Info>,
) -> anyhow::Result<(String, usize)> {

	Render_With(
		Out,

		Source,

		Roots,

		Selector,

		Report,

		Harness,

		Unavailable,

		Build,

		None,
	)
}

/// Render the manifest text with the additive `extensions` block when given;
/// returns `(text, module count)`.
pub fn Render_With(
	Out:&str,

	Source:&str,

	Roots:&[String],

	Selector:&str,

	Report:&super::Compile::Report,

	Harness:&[&str],

	Unavailable:&std::collections::BTreeMap<String, String>,

	Build:Option<&Build_Info>,

	Extensions:Option<&serde_json::Value>,
) -> anyhow::Result<(String, usize)> {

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

		let Output_Bytes = std::fs::read(&Output_Path).map_err(|Cause| {
			anyhow::anyhow!(
				"test manifest: compiled output missing at {}: {Cause}",

				Output_Path.display()
			)
		})?;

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

		let Source_SHA256 = Hosted::Digest::Bytes::Fn(Text.as_bytes());

		let Output_SHA256 = Hosted::Digest::Bytes::Fn(&Output_Bytes);

		let Map_Exists =
			std::path::Path::new(&format!("{}.map", Output_Path.display()))
				.is_file();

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
				"provenance": {
					"map": Map_Exists,
					"outputSHA256": Output_SHA256,
					"sourceSHA256": Source_SHA256,
				},
				"requirements": {
					"css": Classification.Requirements.CSS,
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

	let mut Manifest = serde_json::json!({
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

	if let Some(Info) = Build {
		Manifest["build"] = serde_json::json!({
			"artifact": Info.Artifact,
			"certificate": Info.Certificate,
			"configDigest": Info.Config_Digest,
			"digest": Info.Digest,
			"planDigest": Info.Plan_Digest,
			"program": crate::Test::Build::Program::ID,
			"schema": crate::Test::Build::Program::Schema,
		});
	}

	if let Some(Block) = Extensions {
		Manifest["extensions"] = Block.clone();
	}

	let Text = format!("{}\n", serde_json::to_string_pretty(&Manifest)?);

	Ok((Text, Count))
}

/// Write `vs/land-test/manifest.json` without a build block; returns the count.
pub fn Fn(
	Out:&str,

	Source:&str,

	Roots:&[String],

	Selector:&str,

	Report:&super::Compile::Report,

	Harness:&[&str],

	Unavailable:&std::collections::BTreeMap<String, String>,
) -> anyhow::Result<usize> {

	let (Text, Count) = Render(
		Out,

		Source,

		Roots,

		Selector,

		Report,

		Harness,

		Unavailable,

		None,
	)?;

	Write(Out, &Text)?;

	Ok(Count)
}

/// Render with the build provenance block, write atomically, and return the
/// module count and the written text.
pub fn Fn_With_Build(
	Out:&str,

	Source:&str,

	Roots:&[String],

	Selector:&str,

	Report:&super::Compile::Report,

	Harness:&[&str],

	Unavailable:&std::collections::BTreeMap<String, String>,

	Build:&Build_Info,
) -> anyhow::Result<(usize, String)> {

	let (Text, Count) = Render(
		Out,

		Source,

		Roots,

		Selector,

		Report,

		Harness,

		Unavailable,

		Some(Build),
	)?;

	Write(Out, &Text)?;

	Ok((Count, Text))
}

/// Render with the build provenance block and the additive extension-host
/// test block, write atomically, and return the module count and text.
pub fn Fn_With_Build_And_Extensions(
	Out:&str,

	Source:&str,

	Roots:&[String],

	Selector:&str,

	Report:&super::Compile::Report,

	Harness:&[&str],

	Unavailable:&std::collections::BTreeMap<String, String>,

	Build:&Build_Info,

	Extensions:&serde_json::Value,
) -> anyhow::Result<(usize, String)> {

	let (Text, Count) = Render_With(
		Out,

		Source,

		Roots,

		Selector,

		Report,

		Harness,

		Unavailable,

		Some(Build),

		Some(Extensions),
	)?;

	Write(Out, &Text)?;

	Ok((Count, Text))
}

/// Write the manifest text atomically.
fn Write(Out:&str, Text:&str) -> anyhow::Result<()> {

	let Dir = std::path::Path::new(Out).join("vs/land-test");

	let At = Dir.join("manifest.json");

	Hosted::File::WriteAtomic::Fn(&At, Text).map_err(|Cause| {
		anyhow::anyhow!("test manifest: cannot write {}: {Cause}", At.display())
	})
}
