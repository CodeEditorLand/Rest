//! # Test::TestBuild::ExtensionStage: extension-host staging compiles upstream extension test suites to CommonJS and records tamper-evident provenance
//!
//! The extension-host staging pass compiles the upstream extension test suites
//! to CommonJS, stages the `vscode-api-tests` tree and runner closure, records
//! provenance in manifest/artifact/certificate and stays tamper-evident.

use LibraryRest::Test::Build::{Artifact, Check, Program, Run};

use super::Support;

#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	let Upstream = Support::Synthetic_Upstream(Root);

	Write_Extension_Tree(&Upstream);

	let Target = Root.join("Target");

	// A pre-existing product extension module must survive untouched and stay
	// the external target of a test module's relative import.
	Support::Write(
		&Target,
		"extensions/git/out/main.js",
		"exports.thing = 1;\n",
	);

	let Dependency = Upstream.to_string_lossy().into_owned();

	let Target_Text = Target.to_string_lossy().into_owned();

	let Selected = vec!["vs/x/test".to_string()];

	let Summary = Run::Fn_With(
		&Target_Text,
		&Dependency,
		"out",
		"src",
		&Support::Config(),
		&Selected,
	)
	.expect("build-time test import with extension suites");

	assert_eq!(Summary.Extension_Suites, 8);

	assert_eq!(Summary.Extension_Tests, 5);

	assert_eq!(Summary.Extension_Helpers, 12);

	assert_eq!(Summary.Extension_Fixtures, 5);

	assert_eq!(Summary.Extension_Runner, 3);

	assert!(Summary.Extension_Generated >= 3);

	assert_eq!(
		std::fs::read_to_string(Target.join("extensions/git/out/main.js"))
			.expect("product extension module"),
		"exports.thing = 1;\n",
		"the extension stage never touches a product extension module"
	);

	let Git_Test = Target.join("extensions/git/out/test/git.test.js");

	assert!(Git_Test.is_file(), "extension test module is emitted");

	assert!(
		!Target.join("extensions/git/out/test/git.test.js.map").exists(),
		"converted CommonJS output claims no stale OXC map"
	);

	let Git_Compiled =
		std::fs::read_to_string(&Git_Test).expect("compiled git test");

	assert!(
		Git_Compiled.contains("require("),
		"the extension test is CommonJS: {Git_Compiled}"
	);

	assert!(
		Git_Compiled.starts_with("\"use strict\";\n"),
		"converted extension test begins with the strict directive: {Git_Compiled}"
	);

	assert!(
		!Git_Compiled.contains("import * as"),
		"no static ESM import remains: {Git_Compiled}"
	);

	assert!(
		!Git_Compiled.contains("export function"),
		"no static ESM export remains: {Git_Compiled}"
	);

	assert!(
		Git_Compiled.contains("require(\"../main\")")
			|| Git_Compiled.contains("require('../main')"),
		"a product sibling stays an external relative require: {Git_Compiled}"
	);

	let Git_Index = std::fs::read_to_string(
		Target.join("extensions/git/out/test/index.js"),
	)
	.expect("compiled git index");

	assert!(
		Git_Index.contains("module.exports"),
		"`export = testRunner` is lowered: {Git_Index}"
	);

	assert!(
		Git_Index.contains(
			"require(\"../../../../test/integration/electron/testrunner\")"
		),
		"the test runner import is kept external: {Git_Index}"
	);

	assert!(
		Target.join("extensions/git/out/test/helper.js").is_file(),
		"a local test helper is emitted"
	);

	// The TypeScript extension's unit tests import `../testUtils` from the
	// parent `src/test` helper root, not from `src/test/unit`.
	let Typescript_Out =
		Target.join("extensions/typescript-language-features/out/test");

	assert!(
		Typescript_Out.join("testUtils.js").is_file(),
		"the shared TypeScript testUtils helper is compiled beside out/test/unit"
	);

	assert!(
		Typescript_Out.join("unit/index.js").is_file(),
		"the TypeScript unit runner entry is compiled"
	);

	assert!(
		std::fs::read_to_string(Typescript_Out.join("testUtils.js"))
			.expect("compiled typescript testUtils")
			.starts_with("\"use strict\";\n"),
		"the shared TypeScript helper begins with the strict directive"
	);

	let Typescript_Test =
		std::fs::read_to_string(Typescript_Out.join("unit/unit.test.js"))
			.expect("compiled typescript unit test");

	assert!(
		Typescript_Test.starts_with("\"use strict\";\n"),
		"the TypeScript unit test begins with the strict directive"
	);

	assert!(
		Typescript_Test.contains("require(\"../testUtils")
			|| Typescript_Test.contains("require('../testUtils"),
		"the unit test requires the shared helper by its parent-relative path: \
		 {Typescript_Test}"
	);

	assert!(
		!Typescript_Out.join("smoke/smoke.test.js").exists(),
		"the desktop smoke subtree is skipped by the TypeScript compile root"
	);

	// The `vscode-api-tests` extension tree is staged whole because the product
	// extension compile excludes it.
	assert!(
		Target.join("extensions/vscode-api-tests/out/extension.js").is_file(),
		"the vscode-api-tests product entry is compiled"
	);

	assert!(
		Target.join("extensions/vscode-api-tests/out/utils.js").is_file(),
		"a shared vscode-api-tests helper is compiled"
	);

	assert!(
		Target
			.join(
				"extensions/vscode-api-tests/out/singlefolder-tests/a.test.js"
			)
			.is_file()
	);

	assert!(
		Target
			.join(
				"extensions/vscode-api-tests/out/workspace-tests/workspace.test.js"
			)
			.is_file()
	);

	let Module_Test = Target.join(
		"extensions/vscode-api-tests/out/singlefolder-tests/module.test.js",
	);

	assert!(Module_Test.is_file(), "the module interception test is converted");

	let Module_Compiled =
		std::fs::read_to_string(&Module_Test).expect("compiled module test");

	assert!(
		Module_Compiled.starts_with("\"use strict\";\n"),
		"module.test.js begins with the strict directive"
	);

	assert!(
		Module_Compiled.contains("require("),
		"module.test.js is CommonJS: {Module_Compiled}"
	);

	assert!(
		Module_Compiled.contains("import * as vscode1"),
		"the runtime-written .mjs template literal keeps its ESM text"
	);

	assert!(
		!LibraryRest::Test::Build::Extension::Syntax::Has_Esm_Syntax::Fn(&Module_Compiled),
		"ESM text inside a template literal is not static ESM syntax"
	);

	let API_Test =
		std::fs::read_to_string(Target.join(
			"extensions/vscode-api-tests/out/singlefolder-tests/a.test.js",
		))
		.expect("compiled api test");

	assert!(
		API_Test.starts_with("\"use strict\";\n"),
		"the API test begins with the strict directive"
	);

	assert!(
		API_Test.contains("require(\"../utils.js\")")
			|| API_Test.contains("require('../utils.js')"),
		"a shared vscode-api-tests helper is required internally: {API_Test}"
	);

	assert_eq!(
		std::fs::read_to_string(
			Target.join("extensions/vscode-api-tests/testWorkspace/file.ts")
		)
		.expect("verbatim workspace ts fixture"),
		"export const fixture: number = 1;\n",
		"workspace `.ts` fixtures are carried verbatim, not compiled"
	);

	assert_eq!(
		std::fs::read_to_string(Target.join("test/package.json"))
			.expect("staged test package type"),
		"{\"type\":\"commonjs\"}\n"
	);

	assert!(
		Target.join("test/integration/electron/testrunner.js").is_file(),
		"the upstream CommonJS test runner is staged"
	);

	assert!(Target.join("test/integration/electron/testrunner.d.ts").is_file());

	// Manifest: additive extensions block with suite rows and provenance.
	let Manifest: serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Target.join("out/vs/land-test/manifest.json"))
			.expect("manifest"),
	)
	.expect("manifest json");

	assert_eq!(Manifest["schema"], 2);

	assert_eq!(Manifest["modules"].as_array().expect("unit modules").len(), 1);

	let Extensions = &Manifest["extensions"];

	assert_eq!(Extensions["schema"], 1);

	assert_eq!(Extensions["summary"]["suites"], 8);

	assert_eq!(Extensions["summary"]["tests"], 5);

	assert_eq!(Extensions["summary"]["helpers"], 12);

	assert_eq!(Extensions["summary"]["fixtures"], 5);

	assert_eq!(Extensions["summary"]["runner"], 3);

	assert_eq!(
		Extensions["runner"]["entry"],
		"test/integration/electron/testrunner.js"
	);

	assert_eq!(Extensions["runner"]["nodePath"], "test-runtime/node_modules");

	let Extension_Modules =
		Extensions["modules"].as_array().expect("extension modules");

	assert_eq!(Extension_Modules.len(), 5);

	let Git_Module = Extension_Modules
		.iter()
		.find(|Each| Each["module"] == "extensions/git/out/test/git.test")
		.expect("git test module row");

	assert_eq!(Git_Module["suite"], "git");

	assert_eq!(Git_Module["extension"], "git");

	assert_eq!(Git_Module["source"], "extensions/git/src/test/git.test.ts");

	assert_eq!(Git_Module["output"], "extensions/git/out/test/git.test.js");

	assert_eq!(Git_Module["format"], "commonjs");

	assert_eq!(Git_Module["compiled"], true);

	assert_eq!(Git_Module["provenance"]["map"], false);

	assert_eq!(
		Git_Module["provenance"]["sourceSHA256"],
		Hosted::Digest::Bytes::Fn(
			&std::fs::read(
				Upstream.join("extensions/git/src/test/git.test.ts")
			)
			.unwrap()
		)
	);

	assert_eq!(
		Git_Module["provenance"]["outputSHA256"],
		Hosted::Digest::Bytes::Fn(&std::fs::read(&Git_Test).unwrap())
	);

	assert_eq!(
		Git_Module["runtime"]["available"], false,
		"the synthetic dependency has no pnpm store, so the runner packages are reported unavailable"
	);

	assert!(
		Git_Module["runtime"]["reason"]
			.as_str()
			.unwrap_or("")
			.contains("mocha")
	);

	let Git_Suite = Extensions["suites"]
		.as_array()
		.expect("extension suites")
		.iter()
		.find(|Each| Each["id"] == "git")
		.expect("git suite row");

	assert_eq!(Git_Suite["extension"], "git");

	assert_eq!(Git_Suite["tests"], 1);

	assert_eq!(Git_Suite["helpers"], 2);

	assert_eq!(Git_Suite["developmentPath"], "extensions/git");

	assert_eq!(Git_Suite["testsPath"], "extensions/git/out/test");

	assert_eq!(Git_Suite["workspace"], serde_json::Value::Null);

	// Launch contract: the exact Mountain argv and upstream payload for a
	// suite that opens a temporary empty workspace and grants no proposed API.
	assert_eq!(Git_Suite["launch"]["workspaceKind"], "temporary");

	assert_eq!(
		Git_Suite["launch"]["arguments"],
		serde_json::json!([
			"Open",
			"--extensionDevelopmentPath",
			"extensions/git",
			"--ExtensionTestsPath",
			"extensions/git/out/test"
		])
	);

	assert_eq!(
		Git_Suite["launch"]["proposedApi"]
			.as_array()
			.expect("proposed api grants")
			.len(),
		0
	);

	assert_eq!(
		Git_Suite["launch"]["payload"],
		serde_json::json!([
			["extensionDevelopmentPath", "extensions/git"],
			["extensionTestsPath", "extensions/git/out/test"],
			["enableProposedApi", ""],
			["skipWelcome", "true"]
		])
	);

	let API_Suite = Extensions["suites"]
		.as_array()
		.expect("extension suites")
		.iter()
		.find(|Each| Each["id"] == "vscode-api-tests/singlefolder-tests")
		.expect("api suite row");

	assert_eq!(
		API_Suite["workspace"],
		"extensions/vscode-api-tests/testWorkspace"
	);

	assert_eq!(API_Suite["tests"], 2);

	assert_eq!(API_Suite["helpers"], 1);

	// The API suites open a folder / workspace fixture and receive the
	// upstream `--enable-proposed-api=vscode.vscode-api-tests` grant.
	assert_eq!(API_Suite["launch"]["workspaceKind"], "folder");

	assert_eq!(
		API_Suite["launch"]["proposedApi"],
		serde_json::json!(["vscode.vscode-api-tests"])
	);

	assert_eq!(
		API_Suite["launch"]["arguments"],
		serde_json::json!([
			"Open",
			"--extensionDevelopmentPath",
			"extensions/vscode-api-tests",
			"--ExtensionTestsPath",
			"extensions/vscode-api-tests/out/singlefolder-tests",
			"--Folder",
			"extensions/vscode-api-tests/testWorkspace",
			"--EnableProposedAPI",
			"vscode.vscode-api-tests"
		])
	);

	let Workspace_Suite = Extensions["suites"]
		.as_array()
		.expect("extension suites")
		.iter()
		.find(|Each| Each["id"] == "vscode-api-tests/workspace-tests")
		.expect("workspace suite row");

	assert_eq!(Workspace_Suite["launch"]["workspaceKind"], "workspace");

	let Workspace_Arguments = Workspace_Suite["launch"]["arguments"]
		.as_array()
		.expect("workspace launch arguments");

	assert!(
		Workspace_Arguments.windows(2).any(|Pair| {
			Pair[0] == "--Workspace"
				&& Pair[1]
					== "extensions/vscode-api-tests/testworkspace.code-workspace"
		}),
		"a .code-workspace fixture uses the Workspace flag: {Workspace_Arguments:?}"
	);

	let Typescript_Suite = Extensions["suites"]
		.as_array()
		.expect("extension suites")
		.iter()
		.find(|Each| Each["id"] == "typescript-language-features")
		.expect("typescript suite row");

	assert_eq!(Typescript_Suite["tests"], 1);

	assert_eq!(Typescript_Suite["helpers"], 1);

	assert_eq!(
		Typescript_Suite["testsPath"],
		"extensions/typescript-language-features/out/test/unit"
	);

	// Artifact: extension modules, generated helpers, fixtures and runner.
	let Artifact: serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(
			Target.join(Program::Artifact_Relative_Target),
		)
		.expect("artifact"),
	)
	.expect("artifact json");

	let Artifact_Extensions = &Artifact["extensions"];

	assert_eq!(Artifact_Extensions["summary"]["tests"], 5);

	assert_eq!(Artifact_Extensions["summary"]["helpers"], 12);

	assert_eq!(Artifact_Extensions["summary"]["fixtures"], 5);

	assert_eq!(Artifact_Extensions["summary"]["runner"], 3);

	assert_eq!(
		Artifact_Extensions["summary"]["generated"],
		Summary.Extension_Generated
	);

	assert_eq!(
		Artifact_Extensions["modules"]
			.as_array()
			.expect("artifact ext modules")
			.len(),
		5 + 12 + Summary.Extension_Generated
	);

	assert!(
		Artifact_Extensions["modules"]
			.as_array()
			.expect("artifact ext modules")
			.iter()
			.any(|Each| {
				Each["kind"] == "generated"
					&& Each["output"]
						.as_str()
						.unwrap_or("")
						.ends_with("/_virtual/_rolldown/runtime.js")
			}),
		"the Rolldown runtime helper is recorded as a generated extension row"
	);

	// Certificate: verifies structurally and against the real upstream roots.
	let Certificate = Hosted::Certificate::Read(
		&Target,
		Program::Certificate_Relative_Target,
	)
	.expect("certificate parses");

	assert!(Hosted::Certificate::Verify(&Certificate).is_empty());

	let Source = Upstream.join("src");

	let Source_Text = Source.to_string_lossy().into_owned();

	let Fresh = Artifact::Verify_Freshness(
		&Certificate,
		&Target_Text,
		&Source_Text,
		&LibraryRest::Test::Stage::Harness::Source(),
		&Summary.Config_Digest,
		&Summary.Defines_Digest,
	);

	assert!(Fresh.is_empty(), "{Fresh:?}");

	assert!(
		Certificate
			.Outputs
			.iter()
			.any(|Each| Each.Path == "extensions/git/out/test/git.test.js"),
		"the extension module is a certified output"
	);

	assert!(
		Certificate
			.Outputs
			.iter()
			.any(|Each| Each.Path == "test/integration/electron/testrunner.js"),
		"the runner closure is a certified output"
	);

	assert!(
		Certificate
			.Inputs
			.iter()
			.any(|Each| Each.Path == "extensions/git/src/test/git.test.ts"),
		"the extension source is a certified input"
	);

	assert_eq!(Certificate.Metadata["extensionTests"], serde_json::json!(5));

	assert_eq!(Certificate.Metadata["extensionHelpers"], serde_json::json!(12));

	assert_eq!(Certificate.Metadata["extensionFixtures"], serde_json::json!(5));

	assert_eq!(Certificate.Metadata["extensionRunner"], serde_json::json!(3));

	// Read-only check verifies the staged extension outputs.
	let Checked = Check::Fn(&Target_Text).expect("check");

	assert!(Checked.Problems.is_empty(), "{:?}", Checked.Problems);

	assert_eq!(Checked.Extension_Modules, 5);

	assert_eq!(Checked.Extension_Helpers, 12 + Summary.Extension_Generated);

	// A second pass is deterministic and uses the compile cache.
	let Artifact_Before =
		std::fs::read(Target.join(Program::Artifact_Relative_Target))
			.expect("first artifact bytes");

	let Summary_Second = Run::Fn_With(
		&Target_Text,
		&Dependency,
		"out",
		"src",
		&Support::Config(),
		&Selected,
	)
	.expect("second build-time test import");

	assert_eq!(Summary_Second.Artifact_Digest, Summary.Artifact_Digest);

	assert_eq!(
		Artifact_Before,
		std::fs::read(Target.join(Program::Artifact_Relative_Target))
			.expect("second artifact bytes"),
		"extension staging is deterministic"
	);

	assert!(
		Summary_Second.Cached >= 17,
		"compiled extension modules hit the compile cache"
	);

	// Tampering with a staged extension output is detected by the read-only
	// check through the certificate output row and artifact digest.
	std::fs::write(&Git_Test, "module.exports = 0;\n").expect("tamper");

	let Tampered = Check::Fn(&Target_Text).expect("check tampered");

	assert!(
		Tampered
			.Problems
			.iter()
			.any(|Each| Each.contains("extensions/git/out/test/git.test.js")),
		"{:?}",
		Tampered.Problems
	);
}

/// Write a synthetic upstream tree with `git` and `vscode-api-tests` extension
/// sources plus the upstream runner closure.
fn Write_Extension_Tree(Upstream: &std::path::Path) {
	Support::Write(
		Upstream,
		"extensions/git/src/test/index.ts",
		"import * as path from 'path';\n\
		 import * as testRunner from '../../../../test/integration/electron/testrunner';\n\
		 const options = { ui: 'tdd', timeout: 60000 } as any;\n\
		 testRunner.configure(options);\n\
		 export = testRunner;\n",
	);

	Support::Write(
		Upstream,
		"extensions/git/src/test/helper.ts",
		"export function helper(): number { return 1; }\n",
	);

	Support::Write(
		Upstream,
		"extensions/git/src/test/git.test.ts",
		"import * as assert from 'assert';\n\
		 import { thing } from '../main';\n\
		 import { helper } from './helper';\n\
		 suite('Git', () => {\n\
		 \ttest('uses the product sibling', () => {\n\
		 \t\tassert.strictEqual(thing + helper(), 2);\n\
		 \t});\n\
		 });\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/package.json",
		"{\"name\":\"vscode-api-tests\",\"main\":\"./out/extension\"}\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/testworkspace.code-workspace",
		"{\"folders\":[{\"path\":\"testWorkspace\"},{\"path\":\"testWorkspace2\"}]}\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/testWorkspace/file.ts",
		"export const fixture: number = 1;\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/testWorkspace/simple.txt",
		"simple\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/testWorkspace2/simple.txt",
		"second\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/src/extension.ts",
		"export function activate(): void {}\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/src/utils.ts",
		"export function assertNoRpc(): void {}\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/src/singlefolder-tests/index.ts",
		"import * as testRunner from '../../../../test/integration/electron/testrunner';\n\
		 export = testRunner;\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/src/singlefolder-tests/a.test.ts",
		"import * as assert from 'assert';\n\
		 import * as vscode from 'vscode';\n\
		 import { assertNoRpc } from '../utils';\n\
		 suite('API', () => {\n\
		 \ttest('loads', () => {\n\
		 \t\tassert.ok(vscode);\n\
		 \t\tassertNoRpc();\n\
		 \t});\n\
		 });\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/src/workspace-tests/index.ts",
		"import * as testRunner from '../../../../test/integration/electron/testrunner';\n\
		 export = testRunner;\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/src/workspace-tests/workspace.test.ts",
		"import * as assert from 'assert';\n\
		 suite('Workspace', () => {\n\
		 \ttest('loads', () => { assert.ok(true); });\n\
		 });\n",
	);

	Support::Write(
		Upstream,
		"extensions/vscode-api-tests/src/singlefolder-tests/module.test.ts",
		"import * as assert from 'assert';\n\
		 import * as vscode from 'vscode';\n\
		 import * as fs from 'fs';\n\
		 import * as path from 'path';\n\
		 suite('vscode API - Module Interception', () => {\n\
		 \ttest('writes an ESM fixture', () => {\n\
		 \t\tconst testFile = path.join(__dirname, 'esm-test.mjs');\n\
		 \t\tfs.writeFileSync(testFile, `\n\
		 import * as vscode1 from 'vscode';\n\
		 export function runTest() { return true; }\n\
		 `);\n\
		 \t\tassert.ok(vscode);\n\
		 \t});\n\
		 });\n",
	);

	Support::Write(Upstream, "test/package.json", "{\"type\":\"commonjs\"}\n");

	Support::Write(
		Upstream,
		"test/integration/electron/testrunner.js",
		"'use strict';\n\
		 const paths = require('path');\n\
		 exports.configure = function configure(options) { return options; };\n\
		 exports.run = function run(testsRoot, callback) { return callback(null, 0); };\n",
	);

	Support::Write(
		Upstream,
		"test/integration/electron/testrunner.d.ts",
		"export function run(testsRoot: string[], callback: (error: Error | undefined, failures: number | undefined) => void): void;\n",
	);

	// The TypeScript extension's shared test helper lives one level above
	// `unit/`; the unit test imports `../testUtils`, mirroring the real suite.
	Support::Write(
		Upstream,
		"extensions/typescript-language-features/src/test/testUtils.ts",
		"export function helper(): number { return 1; }\n",
	);

	Support::Write(
		Upstream,
		"extensions/typescript-language-features/src/test/unit/unit.test.ts",
		"import * as assert from 'assert';\n\
		 import { helper } from '../testUtils';\n\
		 suite('TypeScript Unit', () => {\n\
		 \ttest('uses the shared helper', () => { assert.strictEqual(helper(), 1); });\n\
		 });\n",
	);

	Support::Write(
		Upstream,
		"extensions/typescript-language-features/src/test/unit/index.ts",
		"import * as testRunner from '../../../../../test/integration/electron/testrunner';\n\
		 export = testRunner;\n",
	);

	// The desktop smoke subtree is outside the web integration suite and must
	// be skipped by the TypeScript compile root.
	Support::Write(
		Upstream,
		"extensions/typescript-language-features/src/test/smoke/smoke.test.ts",
		"import * as assert from 'assert';\n\
		 suite('TypeScript Smoke', () => {\n\
		 \ttest('is not staged for the web unit suite', () => { assert.ok(true); });\n\
		 });\n",
	);

	// The remaining four compile roots exist in the pinned upstream tree; the
	// synthetic tree needs one placeholder helper in each so the strict plan
	// discovers every declared root.
	for Root in [
		"extensions/markdown-language-features/src/test",
		"extensions/emmet/src/test",
		"extensions/ipynb/src/test",
		"extensions/configuration-editing/src/test",
	] {
		Support::Write(
			Upstream,
			&format!("{Root}/placeholder.ts"),
			"export const placeholder = 1;\n",
		);
	}
}

#[test]
pub fn CommonJs_With_Template_Literal_Esm_Text_Passes() {
	assert!(
		!LibraryRest::Test::Build::Extension::Syntax::Has_Esm_Syntax::Fn(
			"const require_runtime = require(\"./_virtual/_rolldown/runtime.js\");\n\
		suite(\"vscode API - Module Interception\", () => {\n\
		\ttest(\"writes an ESM fixture\", () => {\n\
		\t\tfs.writeFileSync(testFile, `\n\
		import * as vscode1 from 'vscode';\n\
		import { createRequire } from 'node:module';\n\
		export function runTest() { return true; }\n\
		`);\n\
		\t});\n\
		});\n"
		),
		"import/export text inside a template literal is not static ESM"
	);

	assert!(
		!LibraryRest::Test::Build::Extension::Syntax::Has_Esm_Syntax::Fn(
			"const m = import(\"node:module\");\nmodule.exports = { m };\n"
		),
		"dynamic import is valid CommonJS"
	);

	assert!(
		LibraryRest::Test::Build::Extension::Syntax::Has_Esm_Syntax::Fn(
			"import * as vscode from 'vscode';\nexport function runTest() {}\n"
		),
		"real static import/export declarations are flagged"
	);

	assert!(
		LibraryRest::Test::Build::Extension::Syntax::Has_Esm_Syntax::Fn(
			"module.exports = import.meta.url;\n"
		),
		"import.meta is ESM-only"
	);
}

#[test]
pub fn Converted_Modules_Begin_With_Use_Strict() {
	assert!(LibraryRest::Test::Build::Extension::Syntax::Has_Strict_Directive::Fn(
		"\"use strict\";\nconst x = 1;\n"
	));

	assert!(LibraryRest::Test::Build::Extension::Syntax::Has_Strict_Directive::Fn(
		"'use strict';\nconst x = 1;\n"
	));

	assert!(LibraryRest::Test::Build::Extension::Syntax::Has_Strict_Directive::Fn(
		"\u{feff}\n\"use strict\";\nconst x = 1;\n"
	));

	assert!(!LibraryRest::Test::Build::Extension::Syntax::Has_Strict_Directive::Fn(
		"const x = 1;\n"
	));

	assert!(
		!LibraryRest::Test::Build::Extension::Syntax::Has_Strict_Directive::Fn(
			"// comment\n\"use strict\";\nconst x = 1;\n"
		),
		"the directive must be the first statement, not after a comment"
	);
}
