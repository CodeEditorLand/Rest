//! # Test::Build::Compile: bounded parallel OXC compilation of the planned upstream test modules
//!
//! ## Contract
//!
//! - `Compiled`: one emitted module or carried JavaScript test: `Module`
//!   (`vs/.../x.test` for runnable tests, `None` for helpers), `Source`
//!   (relative to `<Source>`), `Output` (relative to `<Out>`), `Test`, `Kind`
//!   (`"test"`/`"helper"`), `Source_SHA256`/`Source_Bytes` from the plan,
//!   `Format` (`esm`/`cjs`/`preserve`/`amd`/`umd`, or `verbatim` for a carried
//!   JavaScript test) and `Cached` (whether the compile cache served the
//!   module).
//! - `Report { Entries, Carried, Cached }`: every emitted/carried runnable or
//!   helper module sorted byte-wise by `Source`, the number of verbatim
//!   fixtures/helpers carried by `Server::Carry::Fn` plus explicit fixture
//!   copies, and the number of cache hits.
//! - `Fn(<Source_Root>, <Out>, <Plan>, <Config>) -> anyhow::Result<Report>`:
//!   derives the test compile policy through `Test::Build::Config::Fn` (product
//!   dialect, source maps on, no minify/mangle, comments on), builds a bounded
//!   `rayon` pool sized by `Test::Build::Jobs::Fn`, compiles every
//!   `Plan::Entry::Compile` file with `Compiler::Struct::Compile` under the
//!   policy (OXC parse, TypeScript type stripping, transform, codegen, map
//!   write), consulting `Test::Build::Cache` first; then carries non-code files
//!   per root with `Server::Carry::Fn` and copies fixture `.tsx`/`.mts`/`.cts`
//!   entries verbatim. Every file is attempted; failures are collected in
//!   sorted entry order and returned together as `Err` naming each source.
//! - `MUST` produce deterministic sorted output: entries come from the sorted
//!   plan, parallel results are collected by index, and the final list is
//!   sorted by `Source`. Worker count and cache hits never change bytes.
//! - `MUST NOT` rebase relative specifiers: outputs mirror the input's position
//!   in the `vs` tree so `../../common/strings.js` keeps resolving to the
//!   compiled product module at `out/vs/base/common/strings.js`.
//! - `Clean(<Out>, <Roots>, <Full>)`: removes stale test outputs before a
//!   compile — for `Full`, every `test`/`tests` directory under `<Out>/vs`;
//!   otherwise the output directory of each effective selected root. Only
//!   directories below `<Out>` are removed; product modules outside a test
//!   directory and the shared compile cache (`Hosted::Cache::Shared::Root`) are
//!   kept.
//!
//! ## Limits
//!
//! - Compiles TypeScript (`.ts`/`.tsx`/`.mts`/`.cts`) only; JavaScript test
//!   files are carried verbatim and listed as `verbatim` entries, all other
//!   non-code files are carried by `Server::Carry::Fn` and hashed by the
//!   artifact, not compiled.
//! - `*.integrationTest.*` files are deliberately not compiled by the unit
//!   stage (a later, separate suite).
//! - The compile cache is advisory: a corrupt/missing record is a miss and the
//!   module is recompiled; it never changes the emitted bytes.
//! - Records one `Rest.Test.Compile` `Hosted::Stage` row around the bounded
//!   worker batch with wall, CPU and peak working set for the Compiler
//!   workload; telemetry is best-effort observation and never changes the
//!   emitted modules or returned errors.

use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::{Compiler, Configuration, Server};

/// One emitted module or carried JavaScript test.
pub struct Compiled {
	/// Module id (`vs/.../x.test`) for a runnable test, else `None`.
	pub Module: Option<String>,

	/// Source path relative to `<Source>` with `/` separators.
	pub Source: String,

	/// Output path relative to `<Out>` with `/` separators.
	pub Output: String,

	/// Whether this module is a runnable unit test.
	pub Test: bool,

	/// `"test"` or `"helper"`.
	pub Kind: &'static str,

	/// Lowercase SHA-256 of the source bytes.
	pub Source_SHA256: String,

	/// Source byte length.
	pub Source_Bytes: u64,

	/// Emitted module kind (`esm`/`cjs`/`preserve`/`amd`/`umd`), or
	/// `verbatim` for a carried JavaScript test.
	pub Format: &'static str,

	/// Whether the compile cache served this module.
	pub Cached: bool,
}

/// What one compile pass produced.
pub struct Report {
	/// Every emitted or carried runnable/helper module, sorted by `Source`.
	pub Entries: Vec<Compiled>,

	/// Number of non-code files and fixture sources carried verbatim.
	pub Carried: usize,

	/// Number of modules restored from the content-addressed compile cache.
	pub Cached: usize,
}

/// Compile the planned test roots and carry fixtures.
pub fn Fn(
	Source_Root: &str,

	Out: &str,

	Plan: &super::Plan::Plan,

	Config: &Configuration::Request::Compiler::RequestCompilerRow,
) -> anyhow::Result<Report> {
	let Test_Config = super::Config::Fn(Config);

	let Config_Digest = super::Config::Fingerprint(&Test_Config);

	let Compiler = Compiler::RestCompiler::Fn(Test_Config.clone());

	let Out_Owned = Out.to_string();

	let Format = super::Config::Module_Format(&Test_Config);

	let (Batch, Measured) = Hosted::Stage::Measure(
		|| -> Result<Vec<Result<Option<Compiled>, String>>, String> {
			let Pool = Hosted::Execution::Rayon::Build_Named(
				super::Jobs::Fn(),
				Hosted::Execution::Topology::RAYON_STACK_BYTES,
				"land-test-compile",
			)
			.map_err(|Cause| {
				format!("test compile: cannot build worker pool: {Cause}")
			})?;

			let Results = Pool.install(|| {
				Plan.Entries
					.par_iter()
					.map(|Each| -> Result<Option<Compiled>, String> {
						if !Each.Compile {
							return Ok(None);
						}

						let Text = Each.Path.to_string_lossy().into_owned();

						let Destination =
							Path::new(&Out_Owned).join(&Each.Output);

						if let Some(Parent) = Destination.parent() {
							std::fs::create_dir_all(Parent).map_err(
								|Cause| {
									format!(
										"test compile: cannot create {}: {Cause}",
										Parent.display()
									)
								},
							)?;
						}

						let Source = std::fs::read_to_string(&Each.Path)
							.map_err(|Cause| {
								format!(
									"test compile: cannot read {}: {Cause}",
									Each.Path.display()
								)
							})?;

						let Key = super::Cache::Key(
							&Config_Digest,
							&Each.Relative,
							Source.as_bytes(),
						);

						let Cached =
							super::Cache::Load(&Out_Owned, &Key, &Destination)
								.map_err(|Cause| {
									format!(
										"test compile: cache {}: {Cause}",
										Each.Relative
									)
								})?;

						if !Cached {
							Compiler
								.Compile(&Text, Source, &Destination)
								.map_err(|Cause| {
									format!(
										"test compile: {}: {Cause}",
										Each.Path.display()
									)
								})?;

							super::Cache::Store(&Out_Owned, &Key, &Destination)
								.map_err(|Cause| {
									format!(
										"test compile: cache store {}: {Cause}",
										Each.Relative
									)
								})?;
						}

						Ok(Some(Compiled {
							Cached,
							Format,
							Kind: match Each.Test {
								true => "test",

								false => "helper",
							},
							Module: Each.Module.clone(),
							Output: Each.Output.clone(),
							Source: Each.Relative.clone(),
							Source_Bytes: Each.Source_Bytes,
							Source_SHA256: Each.Source_SHA256.clone(),
							Test: Each.Test,
						}))
					})
					.collect()
			});

			Ok(Results)
		},
	);

	let Results = match Batch {
		Ok(Results) => {
			let Failed_Count =
				Results.iter().filter(|Each| Each.is_err()).count();

			let Compiled_Count = Results
				.iter()
				.filter(|Each| matches!(*Each, Ok(Some(One)) if !One.Cached))
				.count();

			let Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Changed(Compiled_Count > 0)
			.With_Success(Failed_Count == 0);

			let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
				"Rest.Test.Compile",
				"Element/Rest/Configuration/Source/Test/Build/Compile.rs",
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
				"Rest.Test.Compile",
				"Element/Rest/Configuration/Source/Test/Build/Compile.rs",
				Measured,
				Detail,
			));

			return Err(anyhow::anyhow!("{Cause}"));
		},
	};

	let mut Entries: Vec<Compiled> = Vec::new();

	let mut Failed: Vec<String> = Vec::new();

	let mut Cached = 0usize;

	for Each in Results {
		match Each {
			Ok(Some(One)) => {
				if One.Cached {
					Cached += 1;
				}

				Entries.push(One);
			},

			Ok(None) => {},

			Err(Cause) => {
				Failed.push(Cause);
			},
		}
	}

	if !Failed.is_empty() {
		return Err(anyhow::anyhow!(
			"test compile: {} file(s) failed:\n{}",
			Failed.len(),
			Failed.join("\n")
		));
	}

	let Exclude: Vec<&str> = Plan.Exclude.iter().map(String::as_str).collect();

	let mut Carried = 0usize;

	for Root in &Plan.Roots {
		let Input = Path::new(Source_Root).join(Root);

		let Output = Path::new(Out).join(Root);

		Carried += Server::Carry::Fn(
			&Input.to_string_lossy(),
			&Output.to_string_lossy(),
			&Exclude,
		)?;
	}

	for Each in &Plan.Entries {
		if !Each.Carry_Fixture {
			continue;
		}

		let Destination = Path::new(Out).join(&Each.Output);

		if let Some(Parent) = Destination.parent() {
			std::fs::create_dir_all(Parent).map_err(|Cause| {
				anyhow::anyhow!(
					"test carry: cannot create {}: {Cause}",
					Parent.display()
				)
			})?;
		}

		Hosted::File::Writes::CopyChanged::Fn(&Each.Path, &Destination).map_err(
			|Why| {
				anyhow::anyhow!(
					"test carry: cannot copy {} -> {}: {Why}",
					Each.Path.display(),
					Destination.display()
				)
			},
		)?;

		Carried += 1;
	}

	// JavaScript unit tests are carried verbatim by `Server::Carry::Fn`; list
	// them as runnable entries so the manifest and artifact see them.
	for Each in &Plan.Entries {
		if !Each.Carry_Test {
			continue;
		}

		Entries.push(Compiled {
			Cached: false,
			Format: "verbatim",
			Kind: "test",
			Module: Each.Module.clone(),
			Output: Each.Output.clone(),
			Source: Each.Relative.clone(),
			Source_Bytes: Each.Source_Bytes,
			Source_SHA256: Each.Source_SHA256.clone(),
			Test: true,
		});
	}

	Entries.sort_by(|A, B| A.Source.cmp(&B.Source));

	Ok(Report { Cached, Carried, Entries })
}

/// Remove stale test outputs before a compile. For the full selector, every
/// `test`/`tests` directory under `<Out>/vs` is removed; otherwise only the
/// output directory of each effective selected root. Only directories below
/// `<Out>` are touched; product modules outside a test directory are kept.
pub fn Clean(Out: &str, Roots: &[String], Full: bool) -> anyhow::Result<()> {
	let Out_Path = Path::new(Out);

	if !Out_Path.is_dir() {
		return Ok(());
	}

	let mut Stale: Vec<PathBuf> = Vec::new();

	match Full {
		true => {
			let Vs = Out_Path.join("vs");

			if Vs.is_dir() {
				for Each in walkdir::WalkDir::new(&Vs)
					.into_iter()
					.filter_entry(|Entry| Entry.file_name() != "node_modules")
				{
					let Ok(Entry) = Each else {
						continue;
					};

					if !Entry.file_type().is_dir() {
						continue;
					}

					let Name = Entry.file_name().to_string_lossy();

					if Name == "test" || Name == "tests" {
						Stale.push(Entry.path().to_path_buf());
					}
				}
			}
		},

		false => {
			for Root in super::Plan::Effective_Roots(Roots) {
				let Candidate = Out_Path.join(&Root);

				if Candidate.is_dir() {
					Stale.push(Candidate);
				}
			}
		},
	}

	// Shallowest first: removing an outer test directory removes its nested
	// ones, and a later nested path no longer exists.
	Stale.sort_by(|A, B| {
		A.components()
			.count()
			.cmp(&B.components().count())
			.then_with(|| A.cmp(B))
	});

	for Each in Stale {
		if !Each.starts_with(Out_Path) || !Each.is_dir() {
			continue;
		}

		std::fs::remove_dir_all(&Each).map_err(|Cause| {
			anyhow::anyhow!(
				"test clean: cannot remove stale test output {}: {Cause}",
				Each.display()
			)
		})?;
	}

	Ok(())
}
