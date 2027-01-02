//! # Test::Build::Artifact: content-addressed test artifact and canonical certificate
//!
//! ## Contract
//!
//! - `Assemble(<Out>, <Source>, <Selector>, <Roots>, <Plan>, <Compiled>,
//!   <Config>, <Defines>) -> anyhow::Result<Assembled>`: reads the compiled
//!   modules, their maps, the carried fixtures and the staged harness from
//!   disk, hashes every byte, sorts modules by `Output`, fixtures by `Path` and
//!   harness assets by `Name`, and builds `out/vs/land-test/test-build.json`
//!   (schema `Test::Build::Program::Schema`): `{schema, generator, program,
//!   version, selector, roots, config:{digest, target, module, moduleFormat,
//!   jsx, emitDecoratorsMetadata, experimentalDecorators,
//!   useDefineForClassFields, sourceMap, minify, mangle, comments, generated,
//!   typeStrip, defines, definesDigest}, planDigest, summary:{tests, helpers,
//!   compiled, carried, maps, harness, roots}, modules:[{kind, module, source,
//!   output, sourceSHA256, outputSHA256, sourceBytes, outputBytes, map,
//!   mapSHA256, format}], fixtures:[{path, sha256, bytes}], harness:[{name,
//!   sha256, bytes}], artifactDigest}`. `artifactDigest` is the SHA-256 of the
//!   compact canonical JSON without that field.
//! - `Write(<Target>, <Out>, <Assembled>, <Manifest_Text>, <Runtime>,
//!   <Rewritten>) -> anyhow::Result<Written>`: writes the artifact, then the
//!   canonical `Land.Certificate/1` at
//!   `out/vs/land-test/test-build.certificate.json` (policy `BuildOnly`,
//!   generator `Rest Test::Build`, domain `Rest.TestBuild`, version
//!   `test-build/1`, `Key = Key::Of([MachineVersion, Domain, Version,
//!   planDigest])` with no predecessor dependencies): inputs are every module
//!   source, fixture source, harness asset (`Kind:"Glob"` with the SHA-256),
//!   the compiler config and defines (`Kind:"Section"`); outputs are every
//!   emitted module, map, carried fixture, harness asset, `manifest.json`,
//!   `test-build.json`, `test-runtime.json` and curated `src/` fixture
//!   (`Kind:"File"`, policy `BuildOnly`, paths relative to `<Target>`); stages
//!   `plan`, `compile`, `rewrite`, `artifact`; invariants `OutputsHashed`,
//!   `SortedDeterministic`, `SourceMapsEmitted`, `ModuleOutputsAreJavaScript`,
//!   `FixturesVerbatim`, `HelpersCompiled`, `RuntimeStaged`, `TestOnlyOutputs`;
//!   metadata with every digest/count. The certificate is verified structurally
//!   (`Hosted::Certificate::Verify`) and freshness-checked through
//!   `Verify_Freshness` (`Hosted::Certificate::Fresh::With`) before it is
//!   written: module/fixture input rows are re-hashed from the upstream source
//!   root, harness rows from the harness source directory, the two `config/*`
//!   sections against the recorded config/defines digests, and output rows
//!   canonically below `<Target>`. A failed invariant or verification problem
//!   is refused and no certificate is published.
//! - `MUST` be deterministic: no timestamps, host paths, worker counts or
//!   cache-hit flags enter the artifact or certificate; a second identical
//!   build produces byte-identical artifact and certificate.
//! - `Assemble` and `Write` stream-hash independent module, fixture, harness,
//!   extension and runtime files concurrently on the shared Hosted Rayon pool
//!   and fold rows in plan/compile/extension input order before the existing
//!   sorts, so rows, first error and artifact/certificate bytes are identical
//!   to a sequential pass for any worker count.
//! - `MUST NOT` write outside `<Out>`/`<Target>`; the artifact and certificate
//!   are `BuildOnly` and never checked in.
//!
//! ## Limits
//!
//! - Input rows use generator-owned conventions: module/fixture `Glob` rows
//!   record raw per-file content digests relative to the upstream source root,
//!   harness `Glob` rows relative to the harness source directory, and the
//!   `config/compiler`/`config/defines` `Section` rows are synthesized digests.
//!   `Verify_Freshness` re-hashes the real files at build time; a read-only
//!   `Test::Build::Check::Fn` on `<Target>` alone cannot reach the upstream
//!   checkout, so it self-attests input rows and canonically re-hashes outputs.
//! - The certificate does not digest itself; its own bytes are reported by
//!   `Written.Certificate_Digest` and recorded in the manifest's `build` block,
//!   not in its own `Outputs`.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::{
	Certificate::{DigestRow, Invariant},
	Derivation::{Certificate, Key, MachineVersion},
};

use crate::{Configuration, Define, Test::Stage::Runtime};

/// One compiled or carried runnable/helper module with final output digests.
pub struct Module_Row {
	pub Module: Option<String>,

	pub Kind: &'static str,

	pub Source: String,

	pub Output: String,

	pub Source_SHA256: String,

	pub Output_SHA256: String,

	pub Source_Bytes: u64,

	pub Output_Bytes: u64,

	pub Map: bool,

	pub Map_SHA256: Option<String>,

	pub Map_Bytes: Option<u64>,

	pub Format: &'static str,
}

/// One carried fixture with its content digest.
pub struct Fixture_Row {
	pub Path: String,

	pub SHA256: String,

	pub Bytes: u64,
}

/// One staged harness asset with its content digest.
pub struct Harness_Row {
	pub Name: String,

	pub SHA256: String,

	pub Bytes: u64,
}

/// The assembled artifact and the typed facts the certificate is built from.
pub struct Assembled {
	pub Modules: Vec<Module_Row>,

	pub Fixtures: Vec<Fixture_Row>,

	pub Harness: Vec<Harness_Row>,

	/// Extension-host test modules and generated helpers, target-relative.
	pub Extension_Modules: Vec<super::Extension::Row::Module_Row::Struct>,

	/// Verbatim `vscode-api-tests` fixture files staged in the target.
	pub Extension_Fixtures: Vec<super::Extension::Row::File_Row::Struct>,

	/// Verbatim upstream test runner files staged in the target.
	pub Extension_Runner: Vec<super::Extension::Row::File_Row::Struct>,

	/// Whether every extension fixture and runner file is byte-identical to
	/// its upstream source.
	pub Extension_Fixtures_Verbatim: bool,

	/// The upstream source root the module/fixture input rows are relative to.
	pub Source_Root: String,

	pub Tests: usize,

	pub Helpers: usize,

	pub Expected_Helpers: usize,

	pub Maps: usize,

	pub Fixtures_Verbatim: bool,

	pub Config_Digest: String,

	pub Plan_Digest: String,

	pub Defines_Digest: String,

	pub Artifact_Digest: String,

	pub Artifact_Text: String,

	pub Selector: String,

	pub Roots: Vec<String>,

	pub Config_JSON: serde_json::Value,

	pub Test_Config: Configuration::Request::Compiler::RequestCompilerRow,
}

/// What writing the artifact and certificate produced.
pub struct Written {
	/// SHA-256 of the certificate text.
	pub Certificate_Digest: String,

	/// Artifact path relative to `<Out>`.
	pub Artifact_Path: String,

	/// Certificate path relative to `<Out>`.
	pub Certificate_Path: String,
}

/// Hash every final output and assemble the artifact bytes.
pub fn Assemble(
	Target: &str,

	Out: &str,

	Source: &str,

	Selector: &str,

	Roots: &[String],

	Plan: &super::Plan::Plan,

	Compiled: &super::Compile::Report,

	Config: &Configuration::Request::Compiler::RequestCompilerRow,

	Defines: &[Define::Rule::DefineRuleRow],

	Extensions: &super::Extension::Report::Model::Struct,
) -> anyhow::Result<Assembled> {
	let Test_Config = super::Config::Fn(Config);

	let Config_Digest = super::Config::Fingerprint(&Test_Config);

	let Plan_Digest = super::Plan::Digest(Plan, &Config_Digest);

	let Defines_Digest = Defines_Digest(Defines);

	// Every module source, output and optional map are independent read-only
	// streams; native targets hash them concurrently on the shared Hosted Rayon
	// pool and fold the rows in Compiled order below (then sort by Output), so
	// the rows and the first error in input order match the sequential pass.
	let Module_Results: Vec<anyhow::Result<Module_Row>> =
		Hosted::Execution::Rayon::Map(&Compiled.Entries, |Each| {
			let Source_Path = Path::new(Source).join(&Each.Source);

			let Output_Path = Path::new(Out).join(&Each.Output);

			let (Source_SHA256, Source_Bytes) = Hosted::Digest::Stream::Read(
				&Source_Path,
			)
			.map_err(|Cause| {
				anyhow::anyhow!(
					"test artifact: cannot read source {}: {Cause}",
					Source_Path.display()
				)
			})?;

			let (Output_SHA256, Output_Bytes) = Hosted::Digest::Stream::Read(
				&Output_Path,
			)
			.map_err(|Cause| {
				anyhow::anyhow!(
					"test artifact: cannot read output {}: {Cause}",
					Output_Path.display()
				)
			})?;

			let Map_Path = format!("{}.map", Output_Path.display());

			let (Map, Map_SHA256, Map_Bytes) =
				match Hosted::Digest::Stream::Read(Path::new(&Map_Path)) {
					Ok((SHA256, Bytes)) => (true, Some(SHA256), Some(Bytes)),

					Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {
						(false, None, None)
					},

					Err(Why) => {
						return Err(anyhow::anyhow!(
							"test artifact: cannot read map {Map_Path}: {Why}"
						));
					},
				};

			Ok(Module_Row {
				Format: Each.Format,
				Kind: Each.Kind,
				Map,
				Map_Bytes,
				Map_SHA256,
				Module: Each.Module.clone(),
				Output: Each.Output.clone(),
				Output_Bytes,
				Output_SHA256,
				Source: Each.Source.clone(),
				Source_Bytes,
				Source_SHA256,
			})
		});

	let mut Modules: Vec<Module_Row> = Vec::with_capacity(Module_Results.len());

	for Each in Module_Results {
		Modules.push(Each?);
	}

	Modules.sort_by(|A, B| A.Output.cmp(&B.Output));

	// Every carried fixture source and output is hashed independently; fold the
	// rows and the verbatim flag in Plan order below before the existing sort.
	let Fixture_Results: Vec<anyhow::Result<Option<(Fixture_Row, bool)>>> =
		Hosted::Execution::Rayon::Map(&Plan.Entries, |Each| {
			if !(Each.Carried || Each.Carry_Fixture) {
				return Ok(None);
			}

			let Output_Path = Path::new(Out).join(&Each.Output);

			let Source_Path = Path::new(Source).join(&Each.Relative);

			let (Output_SHA, Output_Bytes) = Hosted::Digest::Stream::Read(
				&Output_Path,
			)
			.map_err(|Cause| {
				anyhow::anyhow!(
					"test artifact: cannot read fixture output {}: {Cause}",
					Output_Path.display()
				)
			})?;

			let (Source_SHA, _) = Hosted::Digest::Stream::Read(&Source_Path)
				.map_err(|Cause| {
					anyhow::anyhow!(
						"test artifact: cannot read fixture source {}: {Cause}",
						Source_Path.display()
					)
				})?;

			let Verbatim = Output_SHA == Source_SHA;

			Ok(Some((
				Fixture_Row {
					Bytes: Output_Bytes,
					Path: Each.Relative.clone(),
					SHA256: Output_SHA,
				},
				Verbatim,
			)))
		});

	let mut Fixtures: Vec<Fixture_Row> = Vec::new();

	let mut Fixtures_Verbatim = true;

	for Each in Fixture_Results {
		if let Some((Row, Verbatim)) = Each? {
			if !Verbatim {
				Fixtures_Verbatim = false;
			}

			Fixtures.push(Row);
		}
	}

	Fixtures.sort_by(|A, B| A.Path.cmp(&B.Path));

	let Harness_Results: Vec<anyhow::Result<Harness_Row>> =
		Hosted::Execution::Rayon::Map(
			crate::Test::Stage::Harness::Files,
			|Name| {
				let Path = Path::new(Out).join("vs/land-test").join(Name);

				let (SHA256, Bytes) = Hosted::Digest::Stream::Read(&Path)
					.map_err(|Cause| {
						anyhow::anyhow!(
							"test artifact: cannot read harness {}: {Cause}",
							Path.display()
						)
					})?;

				Ok(Harness_Row { Bytes, Name: (*Name).to_string(), SHA256 })
			},
		);

	let mut Harness: Vec<Harness_Row> = Vec::new();

	for Each in Harness_Results {
		Harness.push(Each?);
	}

	Harness.sort_by(|A, B| A.Name.cmp(&B.Name));

	let Upstream = Path::new(Source).parent().unwrap_or(Path::new(Source));

	// Every extension module output and optional upstream source is hashed
	// independently; fold the rows in Extensions.Modules order before the sort.
	let Extension_Module_Results: Vec<
		anyhow::Result<super::Extension::Row::Module_Row::Struct>,
	> = Hosted::Execution::Rayon::Map(&Extensions.Modules, |Each| {
		let Output_Path = Path::new(Target).join(&Each.Output);

		let (Output_SHA256, Output_Bytes) =
			Hosted::Digest::Stream::Read(&Output_Path).map_err(|Cause| {
				anyhow::anyhow!(
					"test artifact: cannot read extension output {}: {Cause}",
					Output_Path.display()
				)
			})?;

		let (Source_SHA256, Source_Bytes) = match Each.Source.is_empty() {
			true => (String::new(), 0u64),

			false => {
				let Source_Path = Upstream.join(&Each.Source);

				Hosted::Digest::Stream::Read(&Source_Path).map_err(|Cause| {
					anyhow::anyhow!(
						"test artifact: cannot read extension source \
							 {}: {Cause}",
						Source_Path.display()
					)
				})?
			},
		};

		Ok(super::Extension::Row::Module_Row::Struct {
			Extension: Each.Extension.clone(),

			Format: Each.Format,

			Kind: Each.Kind,

			Module: Each.Module.clone(),

			Output: Each.Output.clone(),

			Output_Bytes,

			Output_SHA256,

			Source: Each.Source.clone(),

			Source_Bytes,

			Source_SHA256,

			Suite: Each.Suite.clone(),
		})
	});

	let mut Extension_Modules: Vec<super::Extension::Row::Module_Row::Struct> = Vec::new();

	for Each in Extension_Module_Results {
		Extension_Modules.push(Each?);
	}

	Extension_Modules.sort_by(|A, B| A.Output.cmp(&B.Output));

	// Every extension fixture source and output is hashed independently; fold
	// the rows and the verbatim flag in Extensions.Fixtures order before the
	// sort.
	let Extension_Fixture_Results: Vec<
		anyhow::Result<(super::Extension::Row::File_Row::Struct, bool)>,
	> = Hosted::Execution::Rayon::Map(&Extensions.Fixtures, |Each| {
		let Source_Path = Upstream.join(&Each.Path);

		let Output_Path = Path::new(Target).join(&Each.Path);

		let (Source_SHA, _) = Hosted::Digest::Stream::Read(&Source_Path)
			.map_err(|Cause| {
				anyhow::anyhow!(
					"test artifact: cannot read extension fixture source {}: \
						 {Cause}",
					Source_Path.display()
				)
			})?;

		let (Output_SHA, Output_Bytes) =
			Hosted::Digest::Stream::Read(&Output_Path).map_err(|Cause| {
				anyhow::anyhow!(
					"test artifact: cannot read extension fixture output {}: \
						 {Cause}",
					Output_Path.display()
				)
			})?;

		let Verbatim = Source_SHA == Output_SHA;

		Ok((
			super::Extension::Row::File_Row::Struct {
				Bytes: Output_Bytes,

				Path: Each.Path.clone(),

				SHA256: Output_SHA,
			},
			Verbatim,
		))
	});

	let mut Extension_Fixtures_Verbatim = true;

	let mut Extension_Fixtures: Vec<super::Extension::Row::File_Row::Struct> = Vec::new();

	for Each in Extension_Fixture_Results {
		let (Row, Verbatim) = Each?;

		if !Verbatim {
			Extension_Fixtures_Verbatim = false;
		}

		Extension_Fixtures.push(Row);
	}

	Extension_Fixtures.sort_by(|A, B| A.Path.cmp(&B.Path));

	// Every extension runner source and output is hashed independently; fold
	// the rows in Extensions.Runner order and keep the shared verbatim flag.
	let Extension_Runner_Results: Vec<
		anyhow::Result<(super::Extension::Row::File_Row::Struct, bool)>,
	> = Hosted::Execution::Rayon::Map(&Extensions.Runner, |Each| {
		let Source_Path = Upstream.join(&Each.Path);

		let Output_Path = Path::new(Target).join(&Each.Path);

		let (Source_SHA, _) = Hosted::Digest::Stream::Read(&Source_Path)
			.map_err(|Cause| {
				anyhow::anyhow!(
					"test artifact: cannot read extension runner source {}: \
						 {Cause}",
					Source_Path.display()
				)
			})?;

		let (Output_SHA, Output_Bytes) =
			Hosted::Digest::Stream::Read(&Output_Path).map_err(|Cause| {
				anyhow::anyhow!(
					"test artifact: cannot read extension runner output {}: \
						 {Cause}",
					Output_Path.display()
				)
			})?;

		let Verbatim = Source_SHA == Output_SHA;

		Ok((
			super::Extension::Row::File_Row::Struct {
				Bytes: Output_Bytes,

				Path: Each.Path.clone(),

				SHA256: Output_SHA,
			},
			Verbatim,
		))
	});

	let mut Extension_Runner: Vec<super::Extension::Row::File_Row::Struct> = Vec::new();

	for Each in Extension_Runner_Results {
		let (Row, Verbatim) = Each?;

		if !Verbatim {
			Extension_Fixtures_Verbatim = false;
		}

		Extension_Runner.push(Row);
	}

	Extension_Runner.sort_by(|A, B| A.Path.cmp(&B.Path));

	let Tests = Modules.iter().filter(|Each| Each.Kind == "test").count();

	let Helpers = Modules.len().saturating_sub(Tests);

	let Expected_Helpers =
		Plan.Entries.iter().filter(|Each| Each.Compile && !Each.Test).count();

	let Maps = Modules.iter().filter(|Each| Each.Map).count();

	let Modules_JSON: Vec<serde_json::Value> = Modules
		.iter()
		.map(|Each| {
			serde_json::json!({
				"format": Each.Format,
				"kind": Each.Kind,
				"map": Each.Map,
				"mapSHA256": Each.Map_SHA256,
				"module": Each.Module,
				"output": Each.Output,
				"outputBytes": Each.Output_Bytes,
				"outputSHA256": Each.Output_SHA256,
				"source": Each.Source,
				"sourceBytes": Each.Source_Bytes,
				"sourceSHA256": Each.Source_SHA256,
			})
		})
		.collect();

	let Fixtures_JSON: Vec<serde_json::Value> = Fixtures
		.iter()
		.map(|Each| {
			serde_json::json!({
				"bytes": Each.Bytes,
				"path": Each.Path,
				"sha256": Each.SHA256,
			})
		})
		.collect();

	let Harness_JSON: Vec<serde_json::Value> = Harness
		.iter()
		.map(|Each| {
			serde_json::json!({
				"bytes": Each.Bytes,
				"name": Each.Name,
				"sha256": Each.SHA256,
			})
		})
		.collect();

	let Extension_Modules_JSON: Vec<serde_json::Value> = Extension_Modules
		.iter()
		.map(|Each| {
			serde_json::json!({
				"bytes": Each.Output_Bytes,
				"extension": Each.Extension,
				"format": Each.Format,
				"kind": Each.Kind,
				"module": Each.Module,
				"output": Each.Output,
				"outputSHA256": Each.Output_SHA256,
				"source": match Each.Source.is_empty() {
					true => None,
					false => Some(Each.Source.clone()),
				},
				"sourceBytes": Each.Source_Bytes,
				"sourceSHA256": match Each.Source_SHA256.is_empty() {
					true => None,
					false => Some(Each.Source_SHA256.clone()),
				},
				"suite": Each.Suite,
			})
		})
		.collect();

	let Extension_Fixtures_JSON: Vec<serde_json::Value> = Extension_Fixtures
		.iter()
		.map(|Each| {
			serde_json::json!({
				"bytes": Each.Bytes,
				"path": Each.Path,
				"sha256": Each.SHA256,
			})
		})
		.collect();

	let Extension_Runner_JSON: Vec<serde_json::Value> = Extension_Runner
		.iter()
		.map(|Each| {
			serde_json::json!({
				"bytes": Each.Bytes,
				"path": Each.Path,
				"sha256": Each.SHA256,
			})
		})
		.collect();

	let Extension_Tests =
		Extension_Modules.iter().filter(|Each| Each.Kind == "test").count();

	let Extension_Helpers =
		Extension_Modules.iter().filter(|Each| Each.Kind == "helper").count();

	let Extension_Generated = Extension_Modules
		.iter()
		.filter(|Each| Each.Kind == "generated")
		.count();

	let Extensions_JSON = serde_json::json!({
		"fixtures": Extension_Fixtures_JSON,
		"generated": Extension_Generated,
		"generator": "Rest Test::Build::Extension",
		"helpers": Extension_Helpers,
		"modules": Extension_Modules_JSON,
		"runner": Extension_Runner_JSON,
		"schema": 1,
		"summary": {
			"compiled": Extension_Tests + Extension_Helpers,
			"fixtures": Extension_Fixtures.len(),
			"generated": Extension_Generated,
			"helpers": Extension_Helpers,
			"runner": Extension_Runner.len(),
			"suites": crate::Test::Build::Extension::Catalog::Suites::Const.len(),
			"tests": Extension_Tests,
		},
	});

	let Config_JSON = serde_json::json!({
		"comments": Test_Config.Comments,
		"defines": Defines.len(),
		"definesDigest": Defines_Digest.clone(),
		"digest": Config_Digest.clone(),
		"emitDecoratorsMetadata": Test_Config.EmitDecoratorsMetadata,
		"experimentalDecorators": Test_Config.ExperimentalDecorators,
		"generated": Test_Config.Generated,
		"jsx": Test_Config.JSX,
		"mangle": Test_Config.Mangle,
		"minify": Test_Config.Minify,
		"module": Test_Config.Module.clone(),
		"moduleFormat": Test_Config.ModuleFormat.As_str(),
		"sourceMap": Test_Config.SourceMap,
		"target": Test_Config.Target.clone(),
		"typeStrip": true,
		"useDefineForClassFields": Test_Config.UseDefineForClassFields,
	});

	let mut Artifact = serde_json::json!({
		"config": Config_JSON,
		"extensions": Extensions_JSON,
		"fixtures": Fixtures_JSON,
		"generator": super::Program::Generator,
		"harness": Harness_JSON,
		"modules": Modules_JSON,
		"planDigest": Plan_Digest.clone(),
		"program": super::Program::ID,
		"roots": Roots,
		"schema": super::Program::Schema,
		"selector": Selector,
		"summary": {
			"carried": Fixtures.len(),
			"compiled": Modules.len(),
			"harness": Harness.len(),
			"helpers": Helpers,
			"maps": Maps,
			"roots": Roots.len(),
			"tests": Tests,
		},
		"version": super::Program::Version,
	});

	let Canonical = serde_json::to_string(&Artifact)
		.map_err(|Cause| anyhow::anyhow!("test artifact: {Cause}"))?;

	let Artifact_Digest = Hosted::Digest::Bytes::Fn(Canonical.as_bytes());

	Artifact["artifactDigest"] = serde_json::json!(Artifact_Digest.clone());

	Ok(Assembled {
		Artifact_Digest,
		Artifact_Text: format!(
			"{}\n",
			serde_json::to_string_pretty(&Artifact)
				.map_err(|Cause| anyhow::anyhow!("test artifact: {Cause}"))?
		),
		Config_Digest,
		Config_JSON,
		Defines_Digest,
		Expected_Helpers,
		Extension_Fixtures,
		Extension_Fixtures_Verbatim,
		Extension_Modules,
		Extension_Runner,
		Fixtures,
		Fixtures_Verbatim,
		Harness,
		Helpers,
		Maps,
		Modules,
		Plan_Digest,
		Roots: Roots.to_vec(),
		Selector: Selector.to_string(),
		Source_Root: Source.to_string(),
		Test_Config,
		Tests,
	})
}

/// Write the artifact and the canonical certificate.
pub fn Write(
	Target: &str,

	Out: &str,

	Assembled: &Assembled,

	Manifest_Text: &str,

	Runtime: &Runtime::Report,

	Rewritten: usize,
) -> anyhow::Result<Written> {
	let Artifact_At =
		Path::new(Out).join(super::Program::Artifact_Relative_Out);

	Hosted::File::Writes::WriteAtomic::Fn(&Artifact_At, &Assembled.Artifact_Text)
		.map_err(|Cause| {
			anyhow::anyhow!(
				"test artifact: cannot write {}: {Cause}",
				Artifact_At.display()
			)
		})?;

	let Artifact_File_SHA =
		Hosted::Digest::Bytes::Fn(Assembled.Artifact_Text.as_bytes());

	let Manifest_SHA = Hosted::Digest::Bytes::Fn(Manifest_Text.as_bytes());

	let mut Outputs: Vec<DigestRow> = Vec::new();

	for Each in &Assembled.Modules {
		Outputs.push(DigestRow {
			Bytes: Each.Output_Bytes,
			Kind: String::from("File"),
			Path: format!("out/{}", Each.Output),
			Policy: String::from("BuildOnly"),
			SHA256: Each.Output_SHA256.clone(),
		});

		if Each.Map {
			Outputs.push(DigestRow {
				Bytes: Each.Map_Bytes.unwrap_or(0),
				Kind: String::from("File"),
				Path: format!("out/{}.map", Each.Output),
				Policy: String::from("BuildOnly"),
				SHA256: Each.Map_SHA256.clone().unwrap_or_default(),
			});
		}
	}

	for Each in &Assembled.Fixtures {
		Outputs.push(DigestRow {
			Bytes: Each.Bytes,
			Kind: String::from("File"),
			Path: format!("out/{}", Each.Path),
			Policy: String::from("BuildOnly"),
			SHA256: Each.SHA256.clone(),
		});
	}

	for Each in &Assembled.Harness {
		Outputs.push(DigestRow {
			Bytes: Each.Bytes,
			Kind: String::from("File"),
			Path: format!("out/vs/land-test/{}", Each.Name),
			Policy: String::from("BuildOnly"),
			SHA256: Each.SHA256.clone(),
		});
	}

	for Each in &Assembled.Extension_Modules {
		Outputs.push(DigestRow {
			Bytes: Each.Output_Bytes,
			Kind: String::from("File"),
			Path: Each.Output.clone(),
			Policy: String::from("BuildOnly"),
			SHA256: Each.Output_SHA256.clone(),
		});
	}

	for Each in &Assembled.Extension_Fixtures {
		Outputs.push(DigestRow {
			Bytes: Each.Bytes,
			Kind: String::from("File"),
			Path: Each.Path.clone(),
			Policy: String::from("BuildOnly"),
			SHA256: Each.SHA256.clone(),
		});
	}

	for Each in &Assembled.Extension_Runner {
		Outputs.push(DigestRow {
			Bytes: Each.Bytes,
			Kind: String::from("File"),
			Path: Each.Path.clone(),
			Policy: String::from("BuildOnly"),
			SHA256: Each.SHA256.clone(),
		});
	}

	Outputs.push(DigestRow {
		Bytes: Manifest_Text.len() as u64,
		Kind: String::from("File"),
		Path: format!("out/{}", super::Program::Manifest_Relative_Out),
		Policy: String::from("BuildOnly"),
		SHA256: Manifest_SHA.clone(),
	});

	Outputs.push(DigestRow {
		Bytes: Assembled.Artifact_Text.len() as u64,
		Kind: String::from("File"),
		Path: super::Program::Artifact_Relative_Target.to_string(),
		Policy: String::from("BuildOnly"),
		SHA256: Artifact_File_SHA.clone(),
	});

	let Runtime_At =
		Path::new(Target).join(super::Program::Runtime_Relative_Target);

	if Runtime_At.is_file() {
		let (SHA256, Bytes) = Hosted::Digest::Stream::Read(&Runtime_At)
			.map_err(|Cause| {
				anyhow::anyhow!(
					"test artifact: cannot read {}: {Cause}",
					Runtime_At.display()
				)
			})?;

		Outputs.push(DigestRow {
			Bytes,
			Kind: String::from("File"),
			Path: super::Program::Runtime_Relative_Target.to_string(),
			Policy: String::from("BuildOnly"),
			SHA256,
		});
	}

	// Runtime fixture files are hashed independently; fold the digest rows in
	// Runtime.Fixtures order so the certificate outputs stay deterministic.
	let Runtime_Fixture_Results: Vec<anyhow::Result<DigestRow>> =
		Hosted::Execution::Rayon::Map(&Runtime.Fixtures, |Fixture| {
			let At = Path::new(Target).join("src").join(Fixture);

			let (SHA256, Bytes) =
				Hosted::Digest::Stream::Read(&At).map_err(|Cause| {
					anyhow::anyhow!(
						"test artifact: cannot read runtime fixture {}: {Cause}",
						At.display()
					)
				})?;

			Ok(DigestRow {
				Bytes,
				Kind: String::from("File"),
				Path: format!("src/{Fixture}"),
				Policy: String::from("BuildOnly"),
				SHA256,
			})
		});

	for Each in Runtime_Fixture_Results {
		Outputs.push(Each?);
	}

	let mut Inputs: Vec<DigestRow> = Vec::new();

	for Each in &Assembled.Modules {
		Inputs.push(DigestRow {
			Bytes: Each.Source_Bytes,
			Kind: String::from("Glob"),
			Path: Each.Source.clone(),
			Policy: String::new(),
			SHA256: Each.Source_SHA256.clone(),
		});
	}

	for Each in &Assembled.Fixtures {
		Inputs.push(DigestRow {
			Bytes: Each.Bytes,
			Kind: String::from("Glob"),
			Path: Each.Path.clone(),
			Policy: String::new(),
			SHA256: Each.SHA256.clone(),
		});
	}

	for Each in &Assembled.Harness {
		Inputs.push(DigestRow {
			Bytes: Each.Bytes,
			Kind: String::from("Glob"),
			Path: format!("harness/{}", Each.Name),
			Policy: String::new(),
			SHA256: Each.SHA256.clone(),
		});
	}

	for Each in &Assembled.Extension_Modules {
		if Each.Source.is_empty() {
			continue;
		}

		Inputs.push(DigestRow {
			Bytes: Each.Source_Bytes,
			Kind: String::from("Glob"),
			Path: Each.Source.clone(),
			Policy: String::new(),
			SHA256: Each.Source_SHA256.clone(),
		});
	}

	for Each in &Assembled.Extension_Fixtures {
		Inputs.push(DigestRow {
			Bytes: Each.Bytes,
			Kind: String::from("Glob"),
			Path: Each.Path.clone(),
			Policy: String::new(),
			SHA256: Each.SHA256.clone(),
		});
	}

	for Each in &Assembled.Extension_Runner {
		Inputs.push(DigestRow {
			Bytes: Each.Bytes,
			Kind: String::from("Glob"),
			Path: Each.Path.clone(),
			Policy: String::new(),
			SHA256: Each.SHA256.clone(),
		});
	}

	Inputs.push(DigestRow {
		Bytes: 0,
		Kind: String::from("Section"),
		Path: String::from("config/compiler"),
		Policy: String::new(),
		SHA256: Assembled.Config_Digest.clone(),
	});

	Inputs.push(DigestRow {
		Bytes: 0,
		Kind: String::from("Section"),
		Path: String::from("config/defines"),
		Policy: String::new(),
		SHA256: Assembled.Defines_Digest.clone(),
	});

	let Outputs_Digest = {
		let mut Material = String::from("land-test-outputs/1\n");

		for Each in &Assembled.Modules {
			Material.push_str(&Each.Output);

			Material.push('\0');

			Material.push_str(&Each.Output_SHA256);

			Material.push('\n');
		}

		for Each in &Assembled.Extension_Modules {
			Material.push_str(&Each.Output);

			Material.push('\0');

			Material.push_str(&Each.Output_SHA256);

			Material.push('\n');
		}

		Hosted::Digest::Bytes::Fn(Material.as_bytes())
	};

	let Stages = vec![
		Hosted::Certificate::Stage {
			Digest: Assembled.Plan_Digest.clone(),

			Key: Assembled.Plan_Digest.clone(),

			Name: String::from("plan"),
		},
		Hosted::Certificate::Stage {
			Digest: Outputs_Digest.clone(),

			Key: Assembled.Config_Digest.clone(),

			Name: String::from("compile"),
		},
		Hosted::Certificate::Stage {
			Digest: Outputs_Digest.clone(),

			Key: Assembled.Defines_Digest.clone(),

			Name: String::from("rewrite"),
		},
		Hosted::Certificate::Stage {
			Digest: Artifact_File_SHA.clone(),

			Key: Assembled.Artifact_Digest.clone(),

			Name: String::from("artifact"),
		},
	];

	let Sorted_Modules = Assembled
		.Modules
		.windows(2)
		.all(|Window| Window[0].Output <= Window[1].Output);

	let Sorted_Fixtures = Assembled
		.Fixtures
		.windows(2)
		.all(|Window| Window[0].Path <= Window[1].Path);

	let Sorted_Harness = Assembled
		.Harness
		.windows(2)
		.all(|Window| Window[0].Name <= Window[1].Name);

	let Outputs_Hashed = Assembled.Modules.iter().all(|Each| {
		Hosted::Digest::Is_Canonical::Fn(&Each.Source_SHA256)
			&& Hosted::Digest::Is_Canonical::Fn(&Each.Output_SHA256)
	});

	let Maps_Emitted = Assembled.Modules.iter().all(|Each| {
		match Each.Format {
			"verbatim" => true,

			_ => {
				Each.Map
					&& Each
						.Map_SHA256
						.as_deref()
						.map(Hosted::Digest::Is_Canonical::Fn)
						.unwrap_or(false)
			},
		}
	});

	let Module_Outputs_Are_JavaScript = Assembled.Modules.iter().all(|Each| {
		matches!(
			Path::new(&Each.Output)
				.extension()
				.and_then(|Each| Each.to_str())
				.unwrap_or(""),
			"js" | "mjs" | "cjs"
		)
	});

	let Helpers_Compiled = Assembled.Helpers == Assembled.Expected_Helpers
		&& Assembled.Tests + Assembled.Helpers == Assembled.Modules.len();

	let Runtime_Staged = Outputs
		.iter()
		.any(|Each| Each.Path == super::Program::Runtime_Relative_Target);

	let Allowed_Extension_Outputs: BBTreeSet<String> = Assembled
		.Extension_Modules
		.iter()
		.map(|Each| Each.Output.clone())
		.chain(
			Assembled.Extension_Fixtures.iter().map(|Each| Each.Path.clone()),
		)
		.chain(Assembled.Extension_Runner.iter().map(|Each| Each.Path.clone()))
		.collect();

	let Test_Only_Outputs = Outputs.iter().all(|Each| {
		Each.Path.starts_with("out/vs/land-test/")
			|| Each.Path.starts_with("src/")
			|| Each.Path == super::Program::Runtime_Relative_Target
			|| (Each.Path.starts_with("out/vs/")
				&& Each
					.Path
					.split('/')
					.any(|Segment| Segment == "test" || Segment == "tests"))
			|| Allowed_Extension_Outputs.contains(&Each.Path)
	});

	let Extension_Modules_Are_CommonJS =
		Assembled.Extension_Modules.iter().all(|Each| {
			matches!(
				Path::new(&Each.Output)
					.extension()
					.and_then(|Each| Each.to_str())
					.unwrap_or(""),
				"js" | "mjs" | "cjs"
			) && matches!(Each.Format, "commonjs" | "generated")
		});

	let Invariants = vec![
		Invariant {
			Detail: String::from(
				"every module has canonical source/output SHA-256 digests",
			),

			ID: String::from("OutputsHashed"),

			Ok: Outputs_Hashed,
		},
		Invariant {
			Detail: String::from(
				"modules by output, fixtures by path, harness by name are \
				 sorted",
			),

			ID: String::from("SortedDeterministic"),

			Ok: Sorted_Modules && Sorted_Fixtures && Sorted_Harness,
		},
		Invariant {
			Detail: String::from(
				"every compiled TypeScript module emitted its source map",
			),

			ID: String::from("SourceMapsEmitted"),

			Ok: Maps_Emitted,
		},
		Invariant {
			Detail: String::from(
				"every runnable/helper output is JavaScript (.js/.mjs/.cjs); \
				 type stripping happened at build time",
			),

			ID: String::from("ModuleOutputsAreJavaScript"),

			Ok: Module_Outputs_Are_JavaScript,
		},
		Invariant {
			Detail: String::from(
				"every carried fixture is byte-identical to its upstream \
				 source",
			),

			ID: String::from("FixturesVerbatim"),

			Ok: Assembled.Fixtures_Verbatim,
		},
		Invariant {
			Detail: String::from(
				"every module is either a test or a compiled helper",
			),

			ID: String::from("HelpersCompiled"),

			Ok: Helpers_Compiled,
		},
		Invariant {
			Detail: String::from(
				"test-runtime.json is staged and recorded as an output",
			),

			ID: String::from("RuntimeStaged"),

			Ok: Runtime_Staged,
		},
		Invariant {
			Detail: String::from(
				"every output is under a test directory, vs/land-test, src/, \
				 test-runtime.json or a declared extension test output/fixture/\
				 runner path; no product module is written",
			),

			ID: String::from("TestOnlyOutputs"),

			Ok: Test_Only_Outputs,
		},
		Invariant {
			Detail: String::from(
				"every extension-host test module is CommonJS JavaScript or a \
				 generated helper",
			),

			ID: String::from("ExtensionModulesAreCommonJS"),

			Ok: Extension_Modules_Are_CommonJS,
		},
		Invariant {
			Detail: String::from(
				"every extension fixture and runner file is byte-identical to \
				 its upstream source",
			),

			ID: String::from("ExtensionFixturesVerbatim"),

			Ok: Assembled.Extension_Fixtures_Verbatim,
		},
	];

	let Failed: Vec<&str> = Invariants
		.iter()
		.filter(|Each| !Each.Ok)
		.map(|Each| Each.ID.as_str())
		.collect();

	if !Failed.is_empty() {
		return Err(anyhow::anyhow!(
			"test build: invariant(s) failed: {}",
			Failed.join(", ")
		));
	}

	let mut Metadata: BBTreeMap<String, serde_json::Value> = BBTreeMap::new();

	for (Meta_Key, Value) in [
		("program", serde_json::json!(super::Program::ID)),
		("version", serde_json::json!(super::Program::Version)),
		("selector", serde_json::json!(Assembled.Selector)),
		("configDigest", serde_json::json!(Assembled.Config_Digest)),
		("planDigest", serde_json::json!(Assembled.Plan_Digest)),
		("definesDigest", serde_json::json!(Assembled.Defines_Digest)),
		("artifact", serde_json::json!(super::Program::Artifact_Relative_Out)),
		("artifactDigest", serde_json::json!(Assembled.Artifact_Digest)),
		("artifactSHA256", serde_json::json!(Artifact_File_SHA)),
		("manifestSHA256", serde_json::json!(Manifest_SHA)),
		("tests", serde_json::json!(Assembled.Tests)),
		("helpers", serde_json::json!(Assembled.Helpers)),
		("fixtures", serde_json::json!(Assembled.Fixtures.len())),
		("harness", serde_json::json!(Assembled.Harness.len())),
		("maps", serde_json::json!(Assembled.Maps)),
		("rewritten", serde_json::json!(Rewritten)),
		("runtimeDigest", serde_json::json!(Runtime.Digest)),
		("runtimeReused", serde_json::json!(Runtime.Reused)),
		("runtimePackages", serde_json::json!(Runtime.Modules.len())),
		("runtimeUnavailable", serde_json::json!(Runtime.Unavailable.len())),
		(
			"extensionTests",
			serde_json::json!(
				Assembled
					.Extension_Modules
					.iter()
					.filter(|Each| Each.Kind == "test")
					.count()
			),
		),
		(
			"extensionHelpers",
			serde_json::json!(
				Assembled
					.Extension_Modules
					.iter()
					.filter(|Each| Each.Kind == "helper")
					.count()
			),
		),
		(
			"extensionGenerated",
			serde_json::json!(
				Assembled
					.Extension_Modules
					.iter()
					.filter(|Each| Each.Kind == "generated")
					.count()
			),
		),
		(
			"extensionFixtures",
			serde_json::json!(Assembled.Extension_Fixtures.len()),
		),
		(
			"extensionRunner",
			serde_json::json!(Assembled.Extension_Runner.len()),
		),
	] {
		Metadata.insert(Meta_Key.to_string(), Value);
	}

	let Input = Key::Of(&[
		MachineVersion.as_bytes(),
		super::Program::Domain.as_bytes(),
		super::Program::Version.as_bytes(),
		Assembled.Plan_Digest.as_bytes(),
	]);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		super::Program::Generator,
		super::Program::Version,
		super::Program::Domain,
		super::Program::Regen,
	)
	.With_Policy("BuildOnly");

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Generator, &Input, &[]);

	Hosted::Provenance::Emit::Attach(&Generator, &mut Certificate);

	Certificate.Inputs = Inputs;

	Certificate.Outputs = Outputs;

	Certificate.Stages = Stages;

	Certificate.Invariants = Invariants;

	Certificate.Metadata = Metadata;

	let Problems = Hosted::Certificate::Verify(&Certificate);

	if !Problems.is_empty() {
		return Err(anyhow::anyhow!(
			"test build certificate: {} problem(s): {}",
			Problems.len(),
			Problems
				.iter()
				.map(|Each| format!("{} {}", Each.Code, Each.Path))
				.collect::<Vec<_>>()
				.join("; ")
		));
	}

	let Problems = Verify_Freshness(
		&Certificate,
		Target,
		&Assembled.Source_Root,
		&crate::Test::Stage::Harness::Source(),
		&Assembled.Config_Digest,
		&Assembled.Defines_Digest,
	);

	if !Problems.is_empty() {
		return Err(anyhow::anyhow!(
			"test build certificate: {} freshness problem(s): {}",
			Problems.len(),
			Problems
				.iter()
				.map(|Each| format!("{} {}", Each.Code, Each.Path))
				.collect::<Vec<_>>()
				.join("; ")
		));
	}

	let Certificate_Text = Hosted::Provenance::Emit::JSON(&Certificate)
		.map_err(|Cause| anyhow::anyhow!("test build certificate: {Cause}"))?;

	let Certificate_Digest =
		Hosted::Digest::Bytes::Fn(Certificate_Text.as_bytes());

	let Certificate_At =
		Path::new(Out).join(super::Program::Certificate_Relative_Out);

	Hosted::File::Writes::WriteAtomic::Fn(&Certificate_At, &Certificate_Text).map_err(
		|Cause| {
			anyhow::anyhow!(
				"test build certificate: cannot write {}: {Cause}",
				Certificate_At.display()
			)
		},
	)?;

	Ok(Written {
		Artifact_Path: super::Program::Artifact_Relative_Out.to_string(),

		Certificate_Digest,

		Certificate_Path: super::Program::Certificate_Relative_Out.to_string(),
	})
}

/// Re-hash one recorded certificate row with the generator's input convention.
///
/// Output rows (`BuildOnly` policy) return `None`, so canonical verification
/// re-hashes them below `<Target>`. Input rows are generator-owned: module and
/// fixture `Glob` rows are raw per-file content digests relative to the
/// upstream source root, `harness/*` `Glob` rows are raw per-file content
/// digests relative to the harness source directory, and the two `config/*`
/// `Section` rows are synthesized digests with no file on disk.
fn Resolve_Input(
	Row: &DigestRow,

	Source: &str,

	Harness_Root: &Path,

	Config_Digest: &str,

	Defines_Digest: &str,
) -> Option<Result<(String, u64), String>> {
	if !Row.Policy.is_empty() {
		return None;
	}

	match Row.Kind.as_str() {
		"Section" => {
			match Row.Path.as_str() {
				"config/compiler" => Some(Ok((Config_Digest.to_string(), 0))),

				"config/defines" => Some(Ok((Defines_Digest.to_string(), 0))),

				_ => None,
			}
		},

		"Glob" => {
			let Upstream =
				Path::new(Source).parent().unwrap_or(Path::new(Source));

			let At = match Row.Path.strip_prefix("harness/") {
				Some(Name) => Harness_Root.join(Name),

				None => {
					match Row.Path.starts_with("extensions/")
						|| Row.Path.starts_with("test/")
					{
						true => Upstream.join(&Row.Path),

						false => Path::new(Source).join(&Row.Path),
					}
				},
			};

			match Hosted::Digest::Stream::Read(&At) {
				Ok((SHA256, Bytes)) => Some(Ok((SHA256, Bytes))),

				Err(Cause) => {
					Some(Err(format!(
						"input `{}`: cannot read {}: {Cause}",
						Row.Path,
						At.display()
					)))
				},
			}
		},

		_ => None,
	}
}

/// Freshness verification for the test-build certificate.
///
/// Module and fixture input rows are re-hashed from the upstream source root
/// `<Source>`, harness input rows from `<Harness_Root>`, the `config/*`
/// sections are compared with the recorded config/defines digests, and every
/// output row is verified canonically below `<Target>`.
pub fn Verify_Freshness(
	Certificate: &Certificate,

	Target: &str,

	Source: &str,

	Harness_Root: &Path,

	Config_Digest: &str,

	Defines_Digest: &str,
) -> Vec<Hosted::Certificate::Problem> {
	Hosted::Certificate::Fresh::With(
		Certificate,
		Path::new(Target),
		|Row, _Root| {
			Resolve_Input(
				Row,
				Source,
				Harness_Root,
				Config_Digest,
				Defines_Digest,
			)
		},
	)
}

/// Content digest of the active fold rules applied to test modules.
fn Defines_Digest(Defines: &[Define::Rule::DefineRuleRow]) -> String {
	let mut Material = String::from("land-test-defines/1\n");

	for Each in Defines {
		for Field in [
			&Each.Source,
			&Each.Export,
			&Each.Member,
			&Each.Object,
			&Each.Global,
			&Each.Literal,
		] {
			Material.push_str(Field);

			Material.push('\0');
		}

		Material.push('\n');
	}

	Hosted::Digest::Bytes::Fn(Material.as_bytes())
}
