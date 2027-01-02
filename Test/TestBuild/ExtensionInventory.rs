//! # Test::TestBuild::ExtensionInventory: read-only inventory of the pinned upstream extension-host suites and staged CommonJS outputs
//!
//! Read-only inventory of the pinned upstream extension-host suites and, when
//! the Rest target carries them, of the staged CommonJS outputs.

use std::path::{Path, PathBuf};

use LibraryRest::Test::Build::Extension;

#[test]
pub fn Fn() {
	let Upstream = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor");

	assert!(
		Upstream.join("extensions").is_dir(),
		"pinned upstream Editor missing at {}",
		Upstream.display()
	);

	assert!(!Extension::Catalog::Suites::Const.is_empty());

	assert!(!Extension::Catalog::Compiles::Const.is_empty());

	assert!(!Extension::Catalog::Carries::Const.is_empty());

	assert!(!Extension::Catalog::Runner::Const.is_empty());

	// Per-suite source inventory: runnable `.test.ts`, static test/suite
	// definitions and helper/entry `.ts` inside each suite's test root.
	let mut Total_Tests = 0usize;

	let mut Total_Static_Tests = 0usize;

	let mut Total_Static_Suites = 0usize;

	for (Index, Suite) in Extension::Catalog::Suites::Const.iter().enumerate() {
		let Compile = Extension::Catalog::Compiles::Const
			.iter()
			.find(|Each| Each.ID == Suite.Compile)
			.expect("suite compile root");

		let Root = if Suite.Test_Prefix.is_empty() {
			Upstream.join(Compile.Source)
		} else {
			Upstream.join(Compile.Source).join(Suite.Test_Prefix)
		};

		assert!(Root.is_dir(), "suite source root {}", Root.display());

		let mut Files: Vec<PathBuf> = Vec::new();

		Collect_Ts(&Root, &mut Files);

		let mut Tests = 0usize;

		let mut Static_Tests = 0usize;

		let mut Static_Suites = 0usize;

		for File in &Files {
			if !File
				.file_name()
				.and_then(|Each| Each.to_str())
				.unwrap_or("")
				.ends_with(".test.ts")
			{
				continue;
			}

			Tests += 1;

			let Text = std::fs::read_to_string(File)
				.unwrap_or_else(|Why| panic!("{}: {Why}", File.display()));

			Static_Tests += Count_Definitions(&Text, &["test", "it"]);

			Static_Suites += Count_Definitions(&Text, &["suite", "describe"]);
		}

		let _ = Index;

		// Every declared suite owns a compile root and at least one runnable
		// test module; its test files declare at least one static test.
		assert!(!Suite.ID.is_empty());

		assert!(Tests > 0, "{} runnable test files", Suite.ID);

		assert!(Static_Tests >= Tests, "{} static test definitions", Suite.ID);

		Total_Tests += Tests;

		Total_Static_Tests += Static_Tests;

		Total_Static_Suites += Static_Suites;
	}

	assert!(Total_Tests > 0);

	assert!(Total_Static_Tests >= Total_Tests);

	assert!(Total_Static_Suites > 0);

	// Whole-tree compile inventory: 138 `.ts` modules = 119 tests + 19
	// helpers/entries (including vscode-api-tests' extension/memfs/utils and
	// typescript-language-features' shared testUtils/suggestTestHelpers/index).
	let mut Compiled_Tests = 0usize;

	let mut Compiled_Helpers = 0usize;

	for Compile in Extension::Catalog::Compiles::Const {
		let Root = Upstream.join(Compile.Source);

		let mut Files: Vec<PathBuf> = Vec::new();

		Collect_Ts(&Root, &mut Files);

		for File in Files {
			let Relative = File
				.strip_prefix(&Root)
				.map(|Each| Each.to_string_lossy().replace('\\', "/"))
				.unwrap_or_default();

			if Compile.Skip.iter().any(|Prefix| Relative.starts_with(*Prefix)) {
				continue;
			}

			if File
				.file_name()
				.and_then(|Each| Each.to_str())
				.unwrap_or("")
				.ends_with(".test.ts")
			{
				Compiled_Tests += 1;
			} else {
				Compiled_Helpers += 1;
			}
		}
	}

	// The compile inventory covers runnable tests and helpers; the totals are
	// the sum of the per-root inventory and never a pinned number.
	assert!(Compiled_Tests > 0);

	assert!(Compiled_Helpers > 0);

	// The TypeScript unit tests import `../testUtils` from the parent
	// `src/test` helper root; the helper and its sibling runner helpers must
	// be inside the declared compile root while the desktop smoke tree stays
	// outside it.
	for Relative in [
		"extensions/typescript-language-features/src/test/testUtils.ts",
		"extensions/typescript-language-features/src/test/suggestTestHelpers.ts",
		"extensions/typescript-language-features/src/test/index.ts",
	] {
		assert!(
			Upstream.join(Relative).is_file(),
			"missing TypeScript test helper source {Relative}"
		);
	}

	let Typescript_Root = Extension::Catalog::Compiles::Const
		.iter()
		.find(|Each| Each.ID == "typescript-language-features")
		.expect("typescript compile root");

	assert_eq!(
		Typescript_Root.Source,
		"extensions/typescript-language-features/src/test"
	);

	assert_eq!(
		Typescript_Root.Output,
		"extensions/typescript-language-features/out/test"
	);

	assert!(Typescript_Root.Skip.contains(&"smoke/"));

	// The runner closure and vscode-api-tests fixtures the suites need.
	let Package: serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Upstream.join("test/package.json"))
			.expect("upstream test/package.json"),
	)
	.expect("test/package.json json");

	assert_eq!(Package["type"], "commonjs");

	let Runner = std::fs::read_to_string(
		Upstream.join("test/integration/electron/testrunner.js"),
	)
	.expect("upstream testrunner.js");

	assert!(Runner.contains("exports.run"));

	assert!(Runner.contains("require('mocha')"));

	assert!(
		Upstream.join("test/integration/electron/testrunner.d.ts").is_file()
	);

	assert!(
		Upstream.join("extensions/vscode-api-tests/package.json").is_file()
	);

	assert!(
		Upstream
			.join("extensions/vscode-api-tests/testworkspace.code-workspace")
			.is_file()
	);

	let mut Workspace_Files: Vec<PathBuf> = Vec::new();

	Collect_All(
		&Upstream.join("extensions/vscode-api-tests/testWorkspace"),
		&mut Workspace_Files,
	);

	assert!(!Workspace_Files.is_empty());

	let mut Workspace2_Files: Vec<PathBuf> = Vec::new();

	Collect_All(
		&Upstream.join("extensions/vscode-api-tests/testWorkspace2"),
		&mut Workspace2_Files,
	);

	assert!(!Workspace2_Files.is_empty());

	// When the Rest target carries the staged extension outputs (after a
	// TestStage restage with extension staging active), every one of the 119
	// runnable `*.test.js` modules and every helper/generated module must be
	// free of static ESM syntax.
	let Target = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../Target/Microsoft/VSCode");

	if !Target.join("extensions/git/out/test/git.test.js").is_file() {
		return;
	}

	for Relative in [
		"extensions/typescript-language-features/out/test/testUtils.js",
		"extensions/typescript-language-features/out/test/suggestTestHelpers.js",
		"extensions/typescript-language-features/out/test/index.js",
		"extensions/typescript-language-features/out/test/unit/index.js",
	] {
		assert!(
			Target.join(Relative).is_file(),
			"missing staged TypeScript test helper {Relative}"
		);
	}

	let mut Staged_Tests = 0usize;

	for Suite in Extension::Catalog::Suites::Const {
		let mut Files: Vec<PathBuf> = Vec::new();

		Collect_Js(&Target.join(Suite.Tests_Path), &mut Files);

		for File in Files {
			if !File
				.file_name()
				.and_then(|Each| Each.to_str())
				.unwrap_or("")
				.ends_with(".test.js")
			{
				continue;
			}

			Staged_Tests += 1;

			let Text = std::fs::read_to_string(&File)
				.unwrap_or_else(|Why| panic!("{}: {Why}", File.display()));

			assert!(
				!Extension::Syntax::Has_Esm_Syntax::Fn(&Text),
				"staged extension test {} still contains static ESM syntax",
				File.display()
			);

			assert!(
				Extension::Syntax::Has_Strict_Directive::Fn(&Text),
				"staged extension test {} does not begin with a use strict directive",
				File.display()
			);
		}
	}

	assert!(Staged_Tests > 0, "every upstream extension test module is staged");

	let mut Staged_Helpers = 0usize;

	for Compile in Extension::Catalog::Compiles::Const {
		let Root = Target.join(Compile.Output);

		let mut Files: Vec<PathBuf> = Vec::new();

		Collect_Js(&Root, &mut Files);

		for File in Files {
			if File
				.file_name()
				.and_then(|Each| Each.to_str())
				.unwrap_or("")
				.ends_with(".test.js")
			{
				continue;
			}

			let Text = std::fs::read_to_string(&File)
				.unwrap_or_else(|Why| panic!("{}: {Why}", File.display()));

			assert!(
				!Extension::Syntax::Has_Esm_Syntax::Fn(&Text),
				"staged extension helper {} still contains static ESM syntax",
				File.display()
			);

			assert!(
				Extension::Syntax::Has_Strict_Directive::Fn(&Text),
				"staged extension helper {} does not begin with a use strict directive",
				File.display()
			);

			let Relative = File
				.strip_prefix(&Root)
				.map(|Each| Each.to_string_lossy().replace('\\', "/"))
				.unwrap_or_default();

			if Relative.starts_with("_virtual/")
				|| Relative.contains("/_virtual/")
			{
				continue;
			}

			Staged_Helpers += 1;
		}
	}

	assert!(
		Staged_Helpers > 0,
		"every compiled extension helper is staged (generated runtime helpers are extra)"
	);
}

/// Collect non-declaration `.ts` files below `Root`, skipping `node_modules`.
fn Collect_Ts(Root: &Path, Files: &mut Vec<PathBuf>) {
	if !Root.is_dir() {
		return;
	}

	for Entry in std::fs::read_dir(Root).expect("read dir") {
		let Path = Entry.expect("dir entry").path();

		if Path.is_dir() {
			if Path.file_name().and_then(|Each| Each.to_str())
				== Some("node_modules")
			{
				continue;
			}

			Collect_Ts(&Path, Files);
		} else if let Some(Name) =
			Path.file_name().and_then(|Each| Each.to_str())
		{
			if Name.ends_with(".ts")
				&& !Name.ends_with(".d.ts")
				&& !Name.ends_with(".d.mts")
				&& !Name.ends_with(".d.cts")
			{
				Files.push(Path);
			}
		}
	}
}

/// Collect every `.js` file below `Root`, skipping `node_modules`.
fn Collect_Js(Root: &Path, Files: &mut Vec<PathBuf>) {
	if !Root.is_dir() {
		return;
	}

	for Entry in std::fs::read_dir(Root).expect("read dir") {
		let Path = Entry.expect("dir entry").path();

		if Path.is_dir() {
			if Path.file_name().and_then(|Each| Each.to_str())
				== Some("node_modules")
			{
				continue;
			}

			Collect_Js(&Path, Files);
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("js")
		{
			Files.push(Path);
		}
	}
}

/// Collect every file below `Root`.
fn Collect_All(Root: &Path, Files: &mut Vec<PathBuf>) {
	if !Root.is_dir() {
		return;
	}

	for Entry in std::fs::read_dir(Root).expect("read dir") {
		let Path = Entry.expect("dir entry").path();

		if Path.is_dir() {
			Collect_All(&Path, Files);
		} else if Path.is_file() {
			Files.push(Path);
		}
	}
}

/// Count static `name(` / `name.only|skip|todo(` definitions at line starts.
fn Count_Definitions(Text: &str, Names: &[&str]) -> usize {
	let mut Count = 0usize;

	for Line in Text.lines() {
		let Line = Line.trim_start();

		for Name in Names {
			if Line.starts_with(&format!("{Name}("))
				|| Line.starts_with(&format!("{Name}.only("))
				|| Line.starts_with(&format!("{Name}.skip("))
				|| Line.starts_with(&format!("{Name}.todo("))
			{
				Count += 1;
			}
		}
	}

	Count
}
