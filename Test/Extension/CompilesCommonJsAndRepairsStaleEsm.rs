//! # Test::Extension::CompilesCommonJsAndRepairsStaleEsm: built-in extension module trees are emitted as CommonJS and stale ESM output from an earlier build is repaired without recompiling its sources

/// Built-in extension module trees are emitted as CommonJS and stale ESM
/// output from an earlier build is repaired without recompiling its sources.
#[tokio::test]
pub async fn Fn() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Target: &'static str =
		Box::leak(Temp.path().to_string_lossy().into_owned().into_boxed_str());

	let Paths = LibraryRest::Layout::RestLayoutRow {
		Dependency: "",

		Extension: "extensions",

		Out: "out",

		Source: "",

		Target,
	};

	let Root = Path::new(Target).join("extensions");

	// Fresh source compile: imports stay external, relative imports become
	// require calls, and CJS globals such as __dirname survive.
	let Fresh = Root.join("fresh");

	std::fs::create_dir_all(Fresh.join("src")).expect("fresh src");

	std::fs::write(
		Fresh.join("package.json"),
		r#"{"name":"fresh","main":"./out/main"}"#,
	)
	.expect("fresh package.json");

	std::fs::write(
		Fresh.join("src").join("util.ts"),
		"export const Helper = 1;\n",
	)
	.expect("fresh util");

	std::fs::write(
		Fresh.join("src").join("main.ts"),

		r#"import * as path from "path";
import * as internalGitHub from "@vscode/internal-github";
import { Helper } from "./util";
export const Root = __dirname;
export const Value = path.join(__dirname, String(Helper), typeof internalGitHub);
"#,
	)
	.expect("fresh main");

	// Stale output from the old ESM emit, with no source to recompile.
	let Stale = Root.join("stale");

	std::fs::create_dir_all(Stale.join("out")).expect("stale out");

	std::fs::write(
		Stale.join("package.json"),
		r#"{"name":"stale","main":"./out/main"}"#,
	)
	.expect("stale package.json");

	std::fs::write(
		Stale.join("out").join("util.js"),
		"export const Helper = 2;\n",
	)
	.expect("stale util");

	std::fs::write(
		Stale.join("out").join("main.js"),
		r#"import * as path from "path";
import { Helper } from "./util";
export const Root = __dirname;
export const Value = path.join(__dirname, String(Helper));
"#,
	)
	.expect("stale main");

	LibraryRest::Extension::Compile::Fn(&Paths)
		.await
		.expect("extension compile");

	let FreshMain = std::fs::read_to_string(Fresh.join("out").join("main.js"))
		.expect("read fresh main");

	assert_commonjs(&FreshMain, "fresh main");

	assert!(
		FreshMain.contains("__dirname"),
		"fresh main keeps __dirname: {FreshMain}"
	);

	assert!(
		FreshMain.contains("require(\"path\")")
			|| FreshMain.contains("require('path')"),
		"fresh main requires node builtins through CommonJS: {FreshMain}"
	);

	assert!(
		FreshMain.contains("@vscode/internal-github"),
		"fresh main keeps the internal GitHub module external: {FreshMain}"
	);

	let FreshUtil = std::fs::read_to_string(Fresh.join("out").join("util.js"))
		.expect("read fresh util");

	assert_commonjs(&FreshUtil, "fresh util");

	assert!(
		FreshUtil.contains("Helper"),
		"fresh util keeps its export: {FreshUtil}"
	);

	let StaleMain = std::fs::read_to_string(Stale.join("out").join("main.js"))
		.expect("read stale main");

	assert_commonjs(&StaleMain, "stale main");

	assert!(
		StaleMain.contains("__dirname"),
		"stale main keeps __dirname: {StaleMain}"
	);

	assert!(
		StaleMain.contains("require(\"./util")
			|| StaleMain.contains("require('./util"),
		"stale main requires its preserved sibling module: {StaleMain}"
	);

	assert_commonjs(
		&std::fs::read_to_string(Stale.join("out").join("util.js"))
			.expect("read stale util"),
		"stale util",
	);
}

fn assert_commonjs(Text: &str, Label: &str) {
	assert!(
		!Text.lines().any(|Line| {
			let Line = Line.trim_start();

			Line.starts_with("import ") || Line.starts_with("export ")
		}),
		"{Label} is still ESM: {Text}"
	);

	assert!(
		Text.contains("exports") || Text.contains("module.exports"),
		"{Label} assigns CommonJS exports: {Text}"
	);
}

use std::path::Path;
