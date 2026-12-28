//! # Test::Build::Plan: deterministic discovery and content hashing of upstream test inputs
//!
//! ## Contract
//!
//! - `Entry`: one selected upstream file below a test root: its absolute
//!   `Path`, slash-normalised `Relative` source path (under `<Source>`),
//!   `Output` path relative to `<Out>`, classification flags (`Compile`,
//!   `Carry_Fixture`, `Carry_Test`, `Carried`, `Test`), optional `Module` id
//!   for runnable tests, and the SHA-256/byte length of the source bytes read
//!   at plan time.
//! - `Plan { Entries, Roots, Exclude }`: the complete selection. `Entries` is
//!   sorted byte-wise by `Relative` (mechanism: `BTreeMap` keyed by the
//!   relative path), `Roots` is the effective root list (covered roots dropped
//!   by `Effective_Roots`, sorted), and `Exclude` is the exclusion list the
//!   selection was made under.
//! - `Fn(<Source_Root>, <Roots>, <Exclude>) -> anyhow::Result<Plan>`: validates
//!   every effective root exists as a directory, walks it with `walkdir`
//!   (sorted by file name, skipping `node_modules` through the exclusion
//!   fragments), drops declarations (`*.d.ts`/`*.d.mts`/`*.d.cts`) and upstream
//!   integration tests (`*.integrationTest.*`), classifies each file:
//!     - `.ts` compiles (fixture `.ts` included, matching upstream `tsc`);
//!     - `.tsx`/`.mts`/`.cts` compile unless under a fixture directory, where
//!       they are carried verbatim (`Carry_Fixture`);
//!     - `.js`/`.jsx`/`.mjs`/`.cjs` files whose name is `*.test.*` are carried
//!       verbatim as runnable tests (`Carry_Test`);
//!     - every other file is carried verbatim (`Carried`).
//!   It reads each selected file's bytes once to record `Source_SHA256` and
//!   `Source_Bytes`; an unreadable file is refused with its path.
//! - `Digest(<Plan>, <Config_Digest>) -> String`: SHA-256 over the canonical
//!   plan material (version, config digest, sorted roots, every entry's
//!   relative path, output, flags and source digest), recorded as the
//!   certificate's plan stage and folded into the input key.
//! - `Effective_Roots`: drops roots covered by another selected root, then
//!   sorts; overlapping selections therefore never compile a file twice.
//! - `Output_Relative`: `.ts`/`.tsx` -> `.js`, `.mts` -> `.mjs`, `.cts` ->
//!   `.cjs`; other extensions have no compiled output.
//!
//! ## Limits
//!
//! - Exclusion fragments are substring matches on the slash-normalised full
//!   path, the same rule the product compile and `Server::Carry::Fn` use.
//! - `Module` ids exist only for `*.test.ts` and `*.test.{js,jsx,mjs,cjs}`
//!   files; `*.test.tsx` is compiled as a helper because upstream has none.
//! - The plan does not write; `Test::Build::Compile::Fn` owns compilation and
//!   `Stage::Manifest` owns the module classification.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

/// One selected upstream file and its source digest.
pub struct Entry {

	/// Absolute (or as given) source path.
	pub Path:PathBuf,

	/// Source path relative to `<Source>` with `/` separators.
	pub Relative:String,

	/// Output path relative to `<Out>` with `/` separators.
	pub Output:String,

	/// Compile this file as TypeScript source.
	pub Compile:bool,

	/// Carry this file verbatim because it is a fixture `.tsx`/`.mts`/`.cts`.
	pub Carry_Fixture:bool,

	/// Carry this JavaScript test file verbatim as a runnable test.
	pub Carry_Test:bool,

	/// Carry this non-code file verbatim (`Server::Carry::Fn`).
	pub Carried:bool,

	/// Whether this file is a runnable unit test.
	pub Test:bool,

	/// Module id (`vs/.../x.test`) for a runnable test, else `None`.
	pub Module:Option<String>,

	/// Lowercase SHA-256 of the source bytes.
	pub Source_SHA256:String,

	/// Source byte length.
	pub Source_Bytes:u64,
}

/// The complete deterministic selection for one test build.
pub struct Plan {

	/// Every selected file, sorted byte-wise by `Relative`.
	pub Entries:Vec<Entry>,

	/// Effective roots, sorted and de-duplicated.
	pub Roots:Vec<String>,

	/// Exclusion fragments the selection was made under.
	pub Exclude:Vec<String>,
}

/// Discover and hash every selected upstream test input.
pub fn Fn(
	Source_Root:&str,

	Roots:&[String],

	Exclude:&[&str],
) -> anyhow::Result<Plan> {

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

			let Compile:bool;

			let Carry_Fixture:bool;

			let Carry_Test:bool;

			let Test:bool;

			let Module:Option<String>;

			let Output:String;

			match Extension {
				"ts" => {
					Test = Name.ends_with(".test.ts");

					Module = match Test {
						true => {
							Some(Relative.trim_end_matches(".ts").to_string())
						},

						false => None,
					};

					Compile = true;

					Carry_Fixture = false;

					Carry_Test = false;

					Output = Output_Relative(&Relative).ok_or_else(|| {
						anyhow::anyhow!(
							"test plan: unsupported extension for {Relative}"
						)
					})?;
				},

				"tsx" | "mts" | "cts" => {
					Test = false;

					Module = None;

					Compile = !Fixture_Dir;

					Carry_Fixture = Fixture_Dir;

					Carry_Test = false;

					Output = match Fixture_Dir {
						true => Relative.clone(),

						false => {
							Output_Relative(&Relative).ok_or_else(|| {
								anyhow::anyhow!(
									"test plan: unsupported extension for {Relative}"
								)
							})?
						},
					};
				},

				"js" | "jsx" | "mjs" | "cjs" => {
					let Script_Test = Is_Script_Test(&Name);

					Test = Script_Test;

					Module = match Script_Test {
						true => Some(Script_Module(&Relative)),

						false => None,
					};

					Compile = false;

					Carry_Fixture = false;

					Carry_Test = Script_Test;

					Output = Relative.clone();
				},

				_ => {
					Test = false;

					Module = None;

					Compile = false;

					Carry_Fixture = false;

					Carry_Test = false;

					Output = Relative.clone();
				},
			}

			let Carried = !Compile && !Carry_Fixture && !Carry_Test;

			let Bytes = std::fs::read(Path).map_err(|Cause| {
				anyhow::anyhow!(
					"test plan: cannot read {}: {Cause}",

					Path.display()
				)
			})?;

			let Source_SHA256 = Hosted::Digest::Bytes::Fn(&Bytes);

			Entries.insert(
				Relative.clone(),

				Entry {
					Carry_Fixture,
					Carry_Test,
					Carried,
					Compile,
					Module,
					Output,
					Path:Path.to_path_buf(),
					Relative,
					Source_Bytes:Bytes.len() as u64,
					Source_SHA256,
					Test,
				},
			);
		}
	}

	Ok(Plan {
		Entries:Entries.into_values().collect(),

		Exclude:Exclude.iter().map(|Each| (*Each).to_string()).collect(),

		Roots:Effective,
	})
}

/// Content digest of a plan and the test compile config digest.
pub fn Digest(Plan:&Plan, Config_Digest:&str) -> String {

	let mut Material:String = String::new();

	Material.push_str("land-test-plan/1\n");

	Material.push_str(Config_Digest);

	Material.push('\n');

	Material.push_str(&Plan.Roots.join(","));

	Material.push('\n');

	for Each in &Plan.Entries {
		Material.push_str(&Each.Relative);

		Material.push('\0');

		Material.push_str(&Each.Output);

		Material.push('\0');

		Material.push_str(&Each.Source_SHA256);

		Material.push('\0');

		Material.push_str(match Each.Compile {
			true => "compile",

			false => {
				match Each.Carry_Test {
					true => "test",

					false => {
						match Each.Carry_Fixture {
							true => "fixture",

							false => "carry",
						}
					},
				}
			},
		});

		Material.push('\n');
	}

	Hosted::Digest::Bytes::Fn(Material.as_bytes())
}

/// Drop roots covered by another selected root, then sort for determinism.
pub fn Effective_Roots(Roots:&[String]) -> Vec<String> {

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
pub fn Output_Relative(Relative:&str) -> Option<String> {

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

/// Whether the file name is a JavaScript unit test carried verbatim.
fn Is_Script_Test(Name:&str) -> bool {

	[".test.js", ".test.jsx", ".test.mjs", ".test.cjs"]
		.iter()
		.any(|Suffix| Name.ends_with(Suffix))
}

/// The module id of a JavaScript test path (its extension stripped).
fn Script_Module(Relative:&str) -> String {

	for Suffix in [".test.js", ".test.jsx", ".test.mjs", ".test.cjs"] {
		if let Some(Stem) = Relative.strip_suffix(Suffix) {
			return format!("{Stem}.test");
		}
	}

	Relative.to_string()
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
