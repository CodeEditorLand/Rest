//! # Test::Stage::Compile: compile the selected upstream test roots in place beside the product tree
//!
//! ## Contract
//!
//! - `Fn(<SourceRoot>, <Out>, <Roots>, <Exclude>, <Config>) ->
//!   anyhow::Result<Report>`: walks every selected root under `<SourceRoot>`
//!   for TypeScript source files (`.ts`, `.tsx`, `.mts`, `.cts`; skipping
//!   `.d.ts`/`.d.mts`/`.d.cts`, non-empty `<Exclude>` fragments and
//!   `*.integrationTest.*`), de-duplicates overlapping roots by the file's
//!   slash-normalised path relative to `<SourceRoot>`, and compiles each file
//!   with `Compiler::Struct::Compile` under the product `<Config>` to
//!   `<Out>/<relative path with the compiled extension>` (`.ts`/`.tsx` ->
//!   `.js`, `.mts` -> `.mjs`, `.cts` -> `.cjs`). It carries every non-code
//!   fixture below each root with `Server::Carry::Fn`, additionally carries
//!   `.tsx`/`.mts`/`.cts` files that live under a fixture directory
//!   (`fixtures`, `fixture`, `testData`, `test-data`, `__fixtures__`,
//!   `test-fixtures`) verbatim, and returns `Report { Compiled, Carried }`.
//! - `Compiled` records, for every successfully compiled module, its relative
//!   source path, relative output path, optional unit module id (for
//!   `*.test.ts`) and `Test` flag; only compiled modules appear in `Report`, so
//!   the manifest is derived from actual compile outcomes.
//! - `MUST` refuse any compile failure: every file is attempted, failures are
//!   collected with the source path and cause, and any failure returns `Err`
//!   (mechanism: `Results` holds `Result` per file and `Failed` is checked
//!   before `Ok`).
//! - `Clean(<Out>, <Roots>, <Full>)`: removes stale test outputs before a
//!   compile — for `Full`, every `test`/`tests` directory under `<Out>/vs`;
//!   otherwise the output directory of each effective selected root. It only
//!   removes directories under `<Out>` and never touches product modules
//!   outside a test directory.
//! - `MUST NOT` rebase relative specifiers: the output mirrors the input's
//!   position in the `vs` tree (`out/vs/<root>`), so `../../common/strings.js`
//!   in a test must keep resolving to the compiled product module at
//!   `out/vs/base/common/strings.js`. The lifecycle walker
//!   (`Compiler::Lifecycle::Run::One`) rewrites specifiers that escape its root
//!   for a relocated output; a test root is not relocated, so this leaf calls
//!   `Compiler::Struct::Compile` directly with the source text (mechanism:
//!   `Compiler.Compile(&Text, Source, &Destination)` without the lifecycle
//!   rebase).
//! - `MUST` reuse the product compiler configuration so test modules are
//!   emitted with the same target/module format as the product tree (mechanism:
//!   `Config.clone()` from `Profile.Config`).
//!
//! ## Limits
//!
//! - Compiles `.ts`/`.tsx`/`.mts`/`.cts` only; `.js`/`.jsx`/`.cjs`/`.mjs`
//!   fixtures are carried verbatim by `Server::Carry::Fn`, not compiled.
//! - `*.integrationTest.*` files are deliberately not compiled by the unit
//!   suite (they are a later, separate suite); helpers under test roots are
//!   compiled, including helper-only test directories discovered by the full
//!   selector.
//! - Fixture `.tsx`/`.mts`/`.cts` files are carried verbatim because upstream
//!   `tsc` does not compile those extensions; `.ts` fixtures are compiled like
//!   upstream (tests reference their `.js`).
//! - Parallelism uses `rayon`; errors are still collected in sorted file order
//!   and reported together.
//!
//! Because: upstream tests import product modules through relative paths
//! (`../../common/strings.js`); compiling them into `out/vs/<root>` must keep
//! those specifiers intact so they resolve to the compiled product tree.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use rayon::prelude::*;

use crate::{Compiler, Configuration, Server};

/// One successfully compiled module.
pub struct Compiled {
	/// The module id (`vs/.../x.test`) when the source is `*.test.ts`.
	pub Module:Option<String>,

	/// The source path relative to `<SourceRoot>` with `/` separators.
	pub Source:String,

	/// The output path relative to `<Out>` with `/` separators.
	pub Output:String,

	/// Whether this module is a unit test (`*.test.ts`), not a helper.
	pub Test:bool,
}

/// What one compile pass produced.
pub struct Report {
	/// Every successfully compiled module, in sorted source order.
	pub Compiled:Vec<Compiled>,

	/// Number of non-code (and fixture `.tsx`/`.mts`/`.cts`) files carried.
	pub Carried:usize,
}

/// One source file selected for compile or special fixture carry.
struct Entry {
	/// Absolute (or as given) source path.
	Path:PathBuf,

	/// Path relative to `<SourceRoot>`, with `/` separators.
	Relative:String,

	/// Compile this file as TypeScript source.
	Compile:bool,

	/// Carry this file verbatim as a fixture (`.tsx`/`.mts`/`.cts` under a
	/// fixture directory).
	Carry_Fixture:bool,
}

/// Compiles the selected test roots in place, carries fixtures, and returns
/// the compiled-module report.
pub fn Fn(
	Source_Root:&str,

	Out:&str,

	Roots:&[String],

	Exclude:&[&str],

	Config:&Configuration::Request::Compiler::Struct,
) -> anyhow::Result<Report> {
	let Compiler = Compiler::Struct::Fn(Config.clone());

	let Effective = Effective_Roots(Roots);

	let mut Entries:BTreeMap<String, Entry> = BTreeMap::new();

	for Root in &Effective {
		let Input = Path::new(Source_Root).join(Root);

		if !Input.is_dir() {
			return Err(anyhow::anyhow!(
				"LandTestRoots: root `{Root}` does not exist at {}",
				Input.display()
			));
		}

		for Each in walkdir::WalkDir::new(&Input).sort_by_file_name() {
			let Ok(Entry) = Each else {
				continue;
			};

			if !Entry.file_type().is_file() {
				continue;
			}

			let Path = Entry.path();

			let Text = Path.to_string_lossy().replace('\\', "/");

			if Exclude
				.iter()
				.any(|Fragment| !Fragment.is_empty() && Text.contains(Fragment))
			{
				continue;
			}

			let Ok(Relative_To_Root) = Path.strip_prefix(&Input) else {
				continue;
			};

			let Relative = format!(
				"{Root}/{}",
				Relative_To_Root.to_string_lossy().replace('\\', "/")
			);

			if Entries.contains_key(&Relative) {
				continue;
			}

			let Name = Path
				.file_name()
				.map(|Each| Each.to_string_lossy().into_owned())
				.unwrap_or_default();

			if Is_Declaration(&Name) || Is_Integration_Test(&Name) {
				continue;
			}

			let Extension =
				Path.extension().and_then(|Each| Each.to_str()).unwrap_or("");

			let Fixture_Dir = In_Fixture_Dir(&Relative);

			let Compile = match Extension {
				"ts" => true,

				"tsx" | "mts" | "cts" => !Fixture_Dir,

				_ => false,
			};

			let Carry_Fixture =
				matches!(Extension, "tsx" | "mts" | "cts") && Fixture_Dir;

			if !Compile && !Carry_Fixture {
				continue;
			}

			Entries.insert(
				Relative.clone(),
				Entry {
					Carry_Fixture,
					Compile,
					Path:Path.to_path_buf(),
					Relative,
				},
			);
		}
	}

	let Entries:Vec<Entry> = Entries.into_values().collect();

	let Results:Vec<Result<Option<Compiled>, String>> = Entries
		.par_iter()
		.map(|Each| -> Result<Option<Compiled>, String> {
			if !Each.Compile {
				return Ok(None);
			}

			let Text = Each.Path.to_string_lossy().into_owned();

			let Destination_Relative = Output_Relative(&Each.Relative)
				.ok_or_else(|| {
					format!(
						"test compile: unsupported extension for {}",
						Each.Relative
					)
				})?;

			let Destination = Path::new(Out).join(&Destination_Relative);

			if let Some(Parent) = Destination.parent() {
				std::fs::create_dir_all(Parent).map_err(|Cause| {
					format!(
						"test compile: cannot create {}: {Cause}",
						Parent.display()
					)
				})?;
			}

			let Source =
				std::fs::read_to_string(&Each.Path).map_err(|Cause| {
					format!(
						"test compile: cannot read {}: {Cause}",
						Each.Path.display()
					)
				})?;

			Compiler.Compile(&Text, Source, &Destination).map_err(|Cause| {
				format!("test compile: {}: {Cause}", Each.Path.display())
			})?;

			let Test = Each.Relative.ends_with(".test.ts");

			let Module = match Test {
				true => Some(Each.Relative.trim_end_matches(".ts").to_string()),

				false => None,
			};

			Ok(Some(Compiled {
				Module,

				Output:Destination_Relative,

				Source:Each.Relative.clone(),

				Test,
			}))
		})
		.collect();

	let mut Compiled:Vec<Compiled> = Vec::new();

	let mut Failed:Vec<String> = Vec::new();

	for Each in Results {
		match Each {
			Ok(Some(One)) => {
				Compiled.push(One);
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

	let mut Carried = 0usize;

	for Root in &Effective {
		let Input = Path::new(Source_Root).join(Root);

		let Output = Path::new(Out).join(Root);

		Carried += Server::Carry::Fn(
			&Input.to_string_lossy(),
			&Output.to_string_lossy(),
			Exclude,
		)?;
	}

	for Each in &Entries {
		if !Each.Carry_Fixture {
			continue;
		}

		let Destination = Path::new(Out).join(&Each.Relative);

		if let Some(Parent) = Destination.parent() {
			std::fs::create_dir_all(Parent)?;
		}

		std::fs::copy(&Each.Path, &Destination).map_err(|Cause| {
			anyhow::anyhow!(
				"test carry: cannot copy {} -> {}: {Cause}",
				Each.Path.display(),
				Destination.display()
			)
		})?;

		Carried += 1;
	}

	Ok(Report { Carried, Compiled })
}

/// Remove stale test outputs before a compile. For the full selector, every
/// `test`/`tests` directory under `<Out>/vs` is removed; otherwise only the
/// output directory of each effective selected root. Only directories below
/// `<Out>` are touched; product modules outside a test directory are kept.
pub fn Clean(Out:&str, Roots:&[String], Full:bool) -> anyhow::Result<()> {
	let Out_Path = Path::new(Out);

	if !Out_Path.is_dir() {
		return Ok(());
	}

	let mut Stale:Vec<PathBuf> = Vec::new();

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
			for Root in Effective_Roots(Roots) {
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

/// Drop roots covered by another selected root, then sort for determinism.
fn Effective_Roots(Roots:&[String]) -> Vec<String> {
	let mut Sorted = Roots.to_vec();

	Sorted.sort_by(|A, B| A.len().cmp(&B.len()).then_with(|| A.cmp(B)));

	let mut Kept:Vec<String> = Vec::new();

	for Root in Sorted {
		let Covered = Kept.iter().any(|Ancestor| {
			Root == *Ancestor || Root.starts_with(&format!("{Ancestor}/"))
		});

		if !Covered {
			Kept.push(Root);
		}
	}

	Kept.sort();

	Kept
}

/// The output path relative to `<Out>` for a compiled source path.
fn Output_Relative(Relative:&str) -> Option<String> {
	let Extension =
		Path::new(Relative).extension().and_then(|Each| Each.to_str())?;

	let Compiled = match Extension {
		"ts" | "tsx" => "js",

		"mts" => "mjs",

		"cts" => "cjs",

		_ => {
			return None;
		},
	};

	Some(
		Path::new(Relative)
			.with_extension(Compiled)
			.to_string_lossy()
			.replace('\\', "/"),
	)
}

/// Whether the file name is a TypeScript declaration.
fn Is_Declaration(Name:&str) -> bool {
	Name.ends_with(".d.ts")
		|| Name.ends_with(".d.mts")
		|| Name.ends_with(".d.cts")
}

/// Whether the file name is an upstream integration test (a later suite).
fn Is_Integration_Test(Name:&str) -> bool {
	Name.ends_with(".integrationTest.ts")
		|| Name.ends_with(".integrationTest.tsx")
		|| Name.ends_with(".integrationTest.mts")
		|| Name.ends_with(".integrationTest.cts")
}

/// Whether any directory segment of the relative path is an upstream fixture
/// directory.
fn In_Fixture_Dir(Relative:&str) -> bool {
	let Segments:Vec<&str> = Relative.split('/').collect();

	Segments[..Segments.len().saturating_sub(1)].iter().any(|Each| {
		matches!(
			*Each,
			"fixtures"
				| "fixture"
				| "testData"
				| "test-data"
				| "__fixtures__"
				| "test-fixtures"
		)
	})
}
