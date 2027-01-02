//! # Test::Build::Extension::Run: compile and stage the upstream extension-host test suites into Target
//!
//! ## Contract
//!
//! - `Fn(<Target>, <Dependency>, <Out>, <Config>) -> anyhow::Result<Report>`: refuses an absent `<Dependency>/extensions` with the empty report, plans the sources, cleans stale outputs, compiles every planned source in the bounded worker pool through the extension compile policy and cache, carries fixtures and the runner closure, converts each compile tree to CommonJS, removes stale maps, collects generated `.js` rows and returns the sorted report.
//!
//! ## Limits
//!
//! - Writes only below Target; records one `Rest.Test.Extension` stage row around the compile batch and one `Rest.Asset.Carry` row around the carry pass; extension outputs are CommonJS only.

/// Compile and stage the upstream extension-host test suites into `<Target>`.
pub fn Fn(
	Target: &str,

	Dependency: &str,

	Out: &str,

	Config: &Configuration::Request::Compiler::RequestCompilerRow,
) -> anyhow::Result<Report> {
	let Upstream = Path::new(Dependency);

	if !Upstream.join("extensions").is_dir() {
		return Ok(Report::Empty());
	}

	let Plan = Plan(Dependency)?;

	let Extension_Config = crate::Test::Build::Config::Fn(Config);

	let Config_Digest = Fingerprint(Config);

	let Compiler = Compiler::RestCompiler::Fn(Extension_Config.clone());

	let Pool = Hosted::Execution::Rayon::Build_Named(
		crate::Test::Build::Jobs::Fn(),
		Hosted::Execution::Topology::RAYON_STACK_BYTES,
		"land-test-extension",
	)
	.map_err(|Cause| {
		anyhow::anyhow!("test extension: cannot build worker pool: {Cause}")
	})?;

	Clean(Target)?;

	let Target_Owned = Target.to_string();

	let Out_Owned = Out.to_string();

	let (Batch, Measured) = Hosted::Stage::Measure(
		|| -> Result<Vec<Result<bool, String>>, String> {
			Ok(Pool.install(|| {
				Plan.par_iter()
					.map(|Each| -> Result<bool, String> {
						let Source_Path = Each.Path.clone();

						let Text = Source_Path.to_string_lossy().into_owned();

						let Destination =
							Path::new(&Target_Owned).join(&Each.Output);

						if let Some(Parent) = Destination.parent() {
							std::fs::create_dir_all(Parent).map_err(
								|Cause| {
									format!(
										"test extension compile: cannot create {}: \
							 {Cause}",
										Parent.display()
									)
								},
							)?;
						}

						let Source = std::fs::read_to_string(&Source_Path)
							.map_err(|Cause| {
								format!(
									"test extension compile: cannot read {}: {Cause}",
									Source_Path.display()
								)
							})?;

						let Key = crate::Test::Build::Cache::Key(
							&Config_Digest,
							&Each.Source,
							Source.as_bytes(),
						);

						let Cached =
							crate::Test::Build::Cache::Load(&Out_Owned, &Key, &Destination)
								.map_err(|Cause| {
									format!(
										"test extension compile: cache {}: {Cause}",
										Each.Source
									)
								})?;

						if !Cached {
							Compiler
								.Compile(&Text, Source, &Destination)
								.map_err(|Cause| {
									format!(
										"test extension compile: {}: {Cause}",
										Source_Path.display()
									)
								})?;

							crate::Test::Build::Cache::Store(&Out_Owned, &Key, &Destination)
								.map_err(|Cause| {
									format!(
										"test extension compile: cache store {}: \
								 {Cause}",
										Each.Source
									)
								})?;
						}

						Ok(Cached)
					})
					.collect()
			}))
		},
	);

	let Results = match Batch {
		Ok(Results) => {
			let Failed_Count =
				Results.iter().filter(|Each| Each.is_err()).count();

			let Compiled_Count = Results
				.iter()
				.filter(|Each| matches!(*Each, Ok(false)))
				.count();

			let Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Changed(Compiled_Count > 0)
			.With_Success(Failed_Count == 0);

			let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
				"Rest.Test.Extension",
				"Element/Rest/Configuration/Source/Test/Build/Extension.rs",
				Measured,
				Detail,
			));

			Results
		},

		Err(Cause) => {
			let Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Success(false);

			let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
				"Rest.Test.Extension",
				"Element/Rest/Configuration/Source/Test/Build/Extension.rs",
				Measured,
				Detail,
			));

			return Err(anyhow::anyhow!("{Cause}"));
		},
	};

	let mut Failed: Vec<String> = Vec::new();

	let mut Cached = 0usize;

	for Each in Results {
		match Each {
			Ok(Hit) => {
				if Hit {
					Cached += 1;
				}
			},

			Err(Cause) => Failed.push(Cause),
		}
	}

	if !Failed.is_empty() {
		return Err(anyhow::anyhow!(
			"test extension compile: {} file(s) failed:\n{}",
			Failed.len(),
			Failed.join("\n")
		));
	}

	let (Carried, Measured) =
		Hosted::Stage::Measure(|| Carry(Upstream, Path::new(Target)));

	let Detail = match &Carried {
		Ok((Fixtures, Runner_Rows)) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Changed(!Fixtures.is_empty() || !Runner_Rows.is_empty())
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Success(false)
		},
	};

	let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
		"Rest.Asset.Carry",
		"Element/Rest/Configuration/Source/Test/Build/Extension.rs",
		Measured,
		Detail,
	));

	let (Fixtures, Runner_Rows) = Carried?;

	let mut Converted = 0usize;

	for Each in Compiles {
		let Out_Root = Path::new(Target).join(Each.Output);

		let (_Count, Did) = Convert_Tree(&Out_Root, Each.Escape)?;

		if Did {
			Converted += 1;
		}
	}

	for Each in Compiles {
		Remove_Maps(&Path::new(Target).join(Each.Output))?;
	}

	let Planned_Outputs: BBTreeSet<String> =
		Plan.iter().map(|Each| Each.Output.clone()).collect();

	let mut Modules: Vec<Module_Row> = Vec::new();

	for Each in &Plan {
		let Output_Path = Path::new(Target).join(&Each.Output);

		let (Output_SHA256, Output_Bytes) =
			Hosted::Digest::Stream::Read(&Output_Path).map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: compiled output missing at {}: {Cause}",
					Output_Path.display()
				)
			})?;

		Modules.push(Module_Row {
			Extension: Each.Extension.clone(),

			Format: "commonjs",

			Kind: match Each.Test {
				true => "test",

				false => "helper",
			},

			Module: match Each.Test {
				true => Some(Each.Output.trim_end_matches(".js").to_string()),

				false => None,
			},

			Output: Each.Output.clone(),

			Output_Bytes,

			Output_SHA256,

			Source: Each.Source.clone(),

			Source_Bytes: Each.Source_Bytes,

			Source_SHA256: Each.Source_SHA256.clone(),

			Suite: Each.Suite.clone(),
		});
	}

	for Each in Compiles {
		let Out_Root = Path::new(Target).join(Each.Output);

		let mut Generated: Vec<PathBuf> = Vec::new();

		Collect_Js(&Out_Root, &mut Generated)?;

		Generated.sort();

		for File in Generated {
			let Relative = File
				.strip_prefix(Path::new(Target))
				.map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: generated output outside target: \
						 {Cause}"
					)
				})?
				.to_string_lossy()
				.replace('\\', "/");

			if Planned_Outputs.contains(&Relative) {
				continue;
			}

			let (SHA256, Bytes) =
				Hosted::Digest::Stream::Read(&File).map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: cannot read generated {}: {Cause}",
						File.display()
					)
				})?;

			Modules.push(Module_Row {
				Extension: Each.Extension.to_string(),

				Format: "generated",

				Kind: "generated",

				Module: None,

				Output: Relative,

				Output_Bytes: Bytes,

				Output_SHA256: SHA256,

				Source: String::new(),

				Source_Bytes: 0,

				Source_SHA256: String::new(),

				Suite: None,
			});
		}
	}

	Modules.sort_by(|A, B| A.Output.cmp(&B.Output));

	Ok(Report { Cached, Converted, Fixtures, Modules, Runner: Runner_Rows })
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use rayon::prelude::*;

use crate::{Compiler, Configuration};

use super::Catalog::Compiles::Const as Compiles;
use super::Convert::Convert_Tree::Fn as Convert_Tree;
use super::Convert::Remove_Maps::Fn as Remove_Maps;
use super::Plan::Plan::Fn as Plan;
use super::Policy::Fingerprint::Fn as Fingerprint;
use super::Report::Model::Struct as Report;
use super::Row::Module_Row::Struct as Module_Row;
use super::Stage::Carry::Fn as Carry;
use super::Stage::Clean::Fn as Clean;
use super::Stage::Collect_Js::Fn as Collect_Js;
