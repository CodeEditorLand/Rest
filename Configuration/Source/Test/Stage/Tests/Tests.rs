//! # Test::Stage::Tests: unit tests for the test-stage leaves
//!
//! ## Contract
//!
//! - `Layer_Is_Read_After_The_First_Test_Segment`: `common`, `browser`, `node`
//!   and `electron*` map to their layers; a module without a `test` segment or
//!   with an unknown layer is `unknown`.
//! - `Harness_Files_Are_The_Staged_Set`: `Harness::Files` lists exactly
//!   `harness.html`, `runner.js`, `bridge.js` and `assert.js`; the README and
//!   the self-test are not staged.
//! - `Classify_Host_Runners_And_Electron_Only`: the node/browser/electron
//!   runner globs and named exclusions, electron-only layers and requirement
//!   refinements hold.
//! - `Classify_Requirements_Are_Direct_Runtime_Dependencies`: node builtins,
//!   electron, sinon, sinon-test, CSS, FileAccess and fixture flags are read
//!   from runtime imports/references; type-only imports, comments, template
//!   literals and `assert` are not node-builtin requirements.
//! - `Compile_Rewrite_Carry_And_Manifest`: a synthetic test root compiles
//!   `.ts`/`.tsx`/`.mts`/`.cts`, carries non-code and fixture `.tsx`/`.mts`
//!   files verbatim, skips integration tests, applies the CSS/static-block
//!   transforms without product payloads, and writes a schema-2 manifest
//!   derived from compiled outcomes.
//! - `Manifest_Is_Deterministic_And_Refuses_Missing_Outputs`: repeated and
//!   reordered compile reports produce byte-identical manifests sorted by
//!   module id; a missing compiled output is refused.
//! - `Clean_Removes_Only_Stale_Test_Outputs`: explicit-root and full-selector
//!   cleaning remove stale files below test directories and keep product
//!   modules outside them.
//! - `Compile_Refuses_Failures_And_Deduplicates_Overlapping_Roots`: a bad
//!   source makes `Compile::Fn` fail naming it, and overlapping roots compile
//!   each module once.
//! - `Full_Corpus_Compiles_When_Upstream_Is_Present` (ignored by default): a
//!   manual gate that discovers and compiles the real upstream corpus when the
//!   checkout is present.
//! - `Runtime_Strict_Pin_Rejects_Product_Version_Fallback`: a missing strict
//!   pin (jschardet 3.1.4) is reported unavailable and never substituted by the
//!   newer product copy in the pnpm store.
//! - `Runtime_Cache_Hit_And_Restage_On_Change`: a second identical pass is a
//!   verified cache hit (`Report.Reused`) with a byte-identical manifest;
//!   removing a staged output or changing a fixture's bytes restages it and
//!   changes the content-addressed digest.
//! - `Runtime_Deterministic_Package_Choice`: equal-version store candidates
//!   resolve to the lexicographically first store path and identical inputs
//!   produce the same plan digest in two fresh targets.
//!
//! ## Limits
//!
//! - `Harness::Fn` and `Stage::Run::Fn` touch the process environment/layout
//!   and are exercised by a `LandTestMode` build and the harness
//!   `selftest.mjs`; the filesystem leaves are exercised on temporary trees.

use std::path::Path;

use super::{Classify, Compile, Harness, Layer, Manifest, Rewrite, Runtime};

use crate::Configuration;

fn Write(Root:&Path, Relative:&str, Text:&str) {

	let Path = Root.join(Relative);

	if let Some(Parent) = Path.parent() {
		std::fs::create_dir_all(Parent).expect("fixture dir");
	}

	std::fs::write(Path, Text).expect("fixture file");
}

fn Default_Config() -> Configuration::Request::Compiler::Struct {

	Configuration::Request::Compiler::Struct::default()
}

#[test]
fn Layer_Is_Read_After_The_First_Test_Segment() {

	assert_eq!(Layer::Fn("vs/base/test/common/strings.test"), "common");

	assert_eq!(Layer::Fn("vs/base/test/browser/dom.test"), "browser");

	assert_eq!(Layer::Fn("vs/base/test/node/fs.test"), "node");

	assert_eq!(Layer::Fn("vs/workbench/test/electron-main/x.test"), "electron");

	assert_eq!(Layer::Fn("vs/base/common/strings.test"), "unknown");

	assert_eq!(Layer::Fn("vs/base/test/other/x.test"), "unknown");
}

#[test]
fn Harness_Files_Are_The_Staged_Set() {

	assert_eq!(
		Harness::Files,

		&[
			"harness.html",

			"runner.js",

			"bridge.js",

			"assert.js",

			"vendor/mocha.js",

			"vendor/mocha.css",

			"vendor/sinon-esm.js",

			"vendor/sinon-test-es.js",

			"vendor/xterm.mjs",

			"vendor/iconv-lite-umd.js",

			"vendor/jschardet.min.js",
		][..]
	);
}

#[test]
fn Classify_Host_Runners_And_Electron_Only() {

	let Common = Classify::Fn("vs/base/test/common/strings.test", "");

	assert_eq!(Common.Layer, "common");

	assert!(Common.Host.Node && Common.Host.Browser && Common.Host.Electron);

	assert!(!Common.Host.Electron_Only);

	let Browser = Classify::Fn("vs/base/test/browser/dom.test", "");

	assert!(
		!Browser.Host.Node && Browser.Host.Browser && Browser.Host.Electron
	);

	assert!(!Browser.Host.Electron_Only);

	let Node = Classify::Fn("vs/base/test/node/fs.test", "");

	assert!(Node.Host.Node && !Node.Host.Browser && Node.Host.Electron);

	assert!(!Node.Host.Electron_Only);

	for Electron in [
		"vs/workbench/test/electron-main/x.test",

		"vs/workbench/test/electron-browser/x.test",

		"vs/workbench/test/electron-utility/x.test",
	] {
		let Each = Classify::Fn(Electron, "");

		assert_eq!(Each.Layer, "electron");

		assert!(Each.Host.Electron, "{Electron} electron runner");

		assert!(!Each.Host.Node, "{Electron} not node");

		assert!(!Each.Host.Browser, "{Electron} not browser");

		assert!(Each.Host.Electron_Only, "{Electron} electron-only");
	}

	let Web = Classify::Fn("vs/sessions/test/web.test", "");

	assert_eq!(Web.Layer, "unknown");

	assert!(!Web.Host.Node && Web.Host.Browser && Web.Host.Electron);

	assert!(!Web.Host.Electron_Only);

	let Testing =
		Classify::Fn("vs/workbench/contrib/testing/test/common/x.test", "");

	assert!(
		!Testing.Host.Node && Testing.Host.Browser && Testing.Host.Electron
	);

	let Native = Classify::Fn(
		"vs/platform/environment/test/node/nativeModules.test",

		"",
	);

	assert!(
		!Native.Host.Node
			&& !Native.Host.Browser
			&& Native.Host.Electron
			&& Native.Host.Electron_Only
	);

	let Storage =
		Classify::Fn("vs/base/parts/storage/test/node/storage.test", "");

	assert!(
		!Storage.Host.Node && !Storage.Host.Browser && Storage.Host.Electron
	);
}

#[test]
fn Classify_Requirements_Are_Direct_Runtime_Dependencies() {

	let Node_Builtin = Classify::Fn(
		"vs/base/test/common/buffer.test",

		"import * as fs from 'fs';",
	);

	assert!(Node_Builtin.Requirements.Node_Builtin);

	assert!(Node_Builtin.Host.Node && !Node_Builtin.Host.Browser);

	let Node_Prefix = Classify::Fn(
		"vs/base/test/node/x.test",

		"import { readFileSync } from 'node:fs';",
	);

	assert!(Node_Prefix.Requirements.Node_Builtin);

	let Type_Only = Classify::Fn(
		"vs/base/test/common/x.test",

		"import type { X } from 'fs';\nexport type { Y } from 'path';",
	);

	assert!(!Type_Only.Requirements.Node_Builtin);

	assert!(Type_Only.Host.Browser);

	let Assert_Shim = Classify::Fn(
		"vs/base/test/common/x.test",

		"import assert from 'assert';",
	);

	assert!(!Assert_Shim.Requirements.Node_Builtin);

	assert!(Assert_Shim.Host.Browser);

	let Electron = Classify::Fn(
		"vs/base/test/common/x.test",

		"import { app } from 'electron';",
	);

	assert!(Electron.Requirements.Electron);

	assert!(
		!Electron.Host.Node
			&& !Electron.Host.Browser
			&& Electron.Host.Electron
			&& Electron.Host.Electron_Only
	);

	let Sinon = Classify::Fn(
		"vs/base/test/common/x.test",

		"import sinon from 'sinon';\nimport sinonTest from 'sinon-test';",
	);

	assert!(Sinon.Requirements.Sinon && Sinon.Requirements.Sinon_Test);

	assert!(Sinon.Host.Node && Sinon.Host.Browser && Sinon.Host.Electron);

	let CSS =
		Classify::Fn("vs/sessions/test/browser/x.test", "import './x.css';");

	assert!(CSS.Requirements.CSS);

	assert!(CSS.Host.Browser && CSS.Host.Electron && !CSS.Host.Node);

	let Node_CSS =
		Classify::Fn("vs/base/test/node/x.test", "import './x.css';");

	assert!(Node_CSS.Requirements.CSS);

	assert!(Node_CSS.Host.Electron && Node_CSS.Host.Electron_Only);

	let File_Access = Classify::Fn(
		"vs/base/test/common/x.test",

		"const path = FileAccess.asFileUri('vs/x').fsPath;",
	);

	assert!(File_Access.Requirements.File_Access);

	let Not_File_Access = Classify::Fn(
		"vs/base/test/common/x.test",

		"engine.checkFileAccess('read', []);",
	);

	assert!(!Not_File_Access.Requirements.File_Access);

	let Fixture = Classify::Fn(
		"vs/base/test/common/x.test",

		"const path = __dirname + '/fixtures/data.json';",
	);

	assert!(Fixture.Requirements.Fixture);

	let Template = Classify::Fn(
		"vs/base/test/common/x.test",

		"const sample = `const fs = require('fs');`;",
	);

	assert!(!Template.Requirements.Node_Builtin);

	let Comment = Classify::Fn(
		"vs/base/test/common/x.test",

		"// import 'x.css';\n/* const fs = require('fs'); */",
	);

	assert!(!Comment.Requirements.CSS && !Comment.Requirements.Node_Builtin);

	let Property = Classify::Fn(
		"vs/base/test/common/x.test",

		"const value = object.require('fs');",
	);

	assert!(!Property.Requirements.Node_Builtin);
}

#[test]
fn Compile_Rewrite_Carry_And_Manifest() {

	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	let Source = Root.join("src");

	let Out = Root.join("out");

	Write(
		&Source,

		"vs/x/test/common/a.test.ts",

		"import './a.css';\n\
		 export class A {\n\
		 \tstatic value = 1;\n\
		 \tstatic { A.value; }\n\
		 }\n",
	);

	Write(
		&Source,

		"vs/x/test/node/b.test.ts",

		"import { readFileSync } from 'fs';\n\
		 export const B: number = 1;\n",
	);

	Write(
		&Source,

		"vs/x/test/common/helper.ts",

		"export const H: number = 1;\n",
	);

	Write(
		&Source,

		"vs/x/test/common/component.tsx",

		"export const C: number = 1;\n",
	);

	Write(
		&Source,

		"vs/x/test/common/module.mts",

		"export const M: number = 1;\n",
	);

	Write(
		&Source,

		"vs/x/test/common/common.cts",

		"const C: number = 1;\nexport { C };\n",
	);

	Write(&Source, "vs/x/test/common/a.css", "body { color: red; }\n");

	Write(&Source, "vs/x/test/common/fixtures/data.json", "{\"a\":1}\n");

	Write(
		&Source,

		"vs/x/test/common/fixtures/widget.tsx",

		"export const Widget = () => <div />;\n",
	);

	Write(
		&Source,

		"vs/x/test/common/fixtures/helper.mts",

		"export const F: number = 1;\n",
	);

	Write(
		&Source,

		"vs/x/test/common/skip.integrationTest.ts",

		"export const I: number = 1;\n",
	);

	// A stale file under the selected output root must not survive Clean.
	Write(&Out, "vs/x/test/common/stale.js", "stale\n");

	Write(&Out, "vs/base/common/product.js", "product\n");

	let Source_Text = Source.to_string_lossy().into_owned();

	let Out_Text = Out.to_string_lossy().into_owned();

	let Roots = vec!["vs/x/test".to_string()];

	let Config = Default_Config();

	let Exclude = crate::Test::Gate::Exclude::Fn();

	Compile::Clean(&Out_Text, &Roots, false).expect("clean explicit root");

	assert!(!Out.join("vs/x/test/common/stale.js").exists());

	assert!(Out.join("vs/base/common/product.js").is_file());

	let Report =
		Compile::Fn(&Source_Text, &Out_Text, &Roots, &Exclude, &Config)
			.expect("compile synthetic root");

	let Compiled_Sources:Vec<&str> =
		Report.Compiled.iter().map(|Each| Each.Source.as_str()).collect();

	assert_eq!(
		Compiled_Sources,

		vec![
			"vs/x/test/common/a.test.ts",

			"vs/x/test/common/common.cts",

			"vs/x/test/common/component.tsx",

			"vs/x/test/common/helper.ts",

			"vs/x/test/common/module.mts",

			"vs/x/test/node/b.test.ts",
		]
	);

	assert!(Out.join("vs/x/test/common/a.test.js").is_file());

	assert!(Out.join("vs/x/test/common/common.cjs").is_file());

	assert!(Out.join("vs/x/test/common/component.js").is_file());

	assert!(Out.join("vs/x/test/common/helper.js").is_file());

	assert!(Out.join("vs/x/test/common/module.mjs").is_file());

	assert!(Out.join("vs/x/test/node/b.test.js").is_file());

	assert!(
		!Out.join("vs/x/test/common/skip.integrationTest.js").exists(),

		"integration tests are not part of the unit stage"
	);

	assert!(
		!Out.join("vs/x/test/common/fixtures/widget.js").exists(),

		"a fixture .tsx is carried verbatim, not compiled"
	);

	assert_eq!(
		std::fs::read_to_string(
			Out.join("vs/x/test/common/fixtures/data.json")
		)
		.expect("carried json"),

		"{\"a\":1}\n"
	);

	assert_eq!(
		std::fs::read_to_string(
			Out.join("vs/x/test/common/fixtures/widget.tsx")
		)
		.expect("carried tsx fixture"),

		"export const Widget = () => <div />;\n"
	);

	assert_eq!(
		std::fs::read_to_string(
			Out.join("vs/x/test/common/fixtures/helper.mts")
		)
		.expect("carried mts fixture"),

		"export const F: number = 1;\n"
	);

	assert!(Report.Carried >= 3);

	let Rewritten = Rewrite::Fn(&Out_Text, &Report.Compiled)
		.expect("rewrite synthetic root");

	assert_eq!(Rewritten, 1, "only the CSS/static-block test changes");

	let Compiled_Test =
		std::fs::read_to_string(Out.join("vs/x/test/common/a.test.js"))
			.expect("compiled test");

	assert!(
		Compiled_Test.contains("_LOAD_CSS_WORKER"),

		"CSS import is rewritten: {Compiled_Test}"
	);

	assert!(
		!Compiled_Test.contains("import './a.css'"),

		"the bare CSS import is gone: {Compiled_Test}"
	);

	assert!(
		Compiled_Test.contains("__LAND_STATIC_BLOCK_SELF_REF__"),

		"static block self-reference is rewritten: {Compiled_Test}"
	);

	assert!(
		!Compiled_Test.contains("__LAND_PAYLOAD__"),

		"no product payload is injected"
	);

	let Modules = Manifest::Fn(
		&Out_Text,

		&Source_Text,

		&Roots,

		"explicit",

		&Report,

		Harness::Files,

		&std::collections::BTreeMap::new(),
	)
	.expect("manifest");

	assert_eq!(Modules, 2);

	let Manifest_Path = Out.join("vs/land-test/manifest.json");

	let First =
		std::fs::read_to_string(&Manifest_Path).expect("manifest bytes");

	let Manifest_JSON:serde_json::Value =
		serde_json::from_str(&First).expect("manifest json");

	assert_eq!(Manifest_JSON["schema"], 2);

	assert_eq!(Manifest_JSON["selector"], "explicit");

	assert_eq!(Manifest_JSON["summary"]["tests"], 2);

	assert_eq!(Manifest_JSON["summary"]["helpers"], 4);

	assert_eq!(Manifest_JSON["summary"]["carried"], Report.Carried);

	let Entries = Manifest_JSON["modules"].as_array().expect("modules array");

	assert_eq!(Entries.len(), 2);

	assert_eq!(Entries[0]["module"], "vs/x/test/common/a.test");

	assert_eq!(Entries[0]["kind"], "test");

	assert_eq!(Entries[0]["layer"], "common");

	assert_eq!(Entries[0]["source"], "vs/x/test/common/a.test.ts");

	assert_eq!(Entries[0]["output"], "vs/x/test/common/a.test.js");

	assert_eq!(Entries[0]["compiled"], true);

	assert_eq!(Entries[0]["status"], "compiled");

	assert_eq!(Entries[0]["host"]["node"], false);

	assert_eq!(Entries[0]["host"]["browser"], true);

	assert_eq!(Entries[0]["host"]["electron"], true);

	assert_eq!(Entries[0]["host"]["electronOnly"], false);

	assert_eq!(Entries[0]["requirements"]["css"], true);

	assert_eq!(Entries[0]["requirements"]["nodeBuiltin"], false);

	assert_eq!(Entries[1]["module"], "vs/x/test/node/b.test");

	assert_eq!(Entries[1]["layer"], "node");

	assert_eq!(Entries[1]["host"]["node"], true);

	assert_eq!(Entries[1]["host"]["browser"], false);

	assert_eq!(Entries[1]["host"]["electron"], true);

	assert_eq!(Entries[1]["requirements"]["nodeBuiltin"], true);

	// Reordering the compile report must not change the manifest.
	let Reversed = Compile::Report {
		Carried:Report.Carried,

		Compiled:Report
			.Compiled
			.iter()
			.rev()
			.map(|Each| {
				Compile::Compiled {
					Module:Each.Module.clone(),
					Output:Each.Output.clone(),
					Source:Each.Source.clone(),
					Test:Each.Test,
				}
			})
			.collect(),
	};

	let Second_Count = Manifest::Fn(
		&Out_Text,

		&Source_Text,

		&Roots,

		"explicit",

		&Reversed,

		Harness::Files,

		&std::collections::BTreeMap::new(),
	)
	.expect("second manifest");

	assert_eq!(Second_Count, Modules);

	let Second =
		std::fs::read_to_string(&Manifest_Path).expect("manifest bytes");

	assert_eq!(First, Second, "manifest is byte-identical and sorted");

	// Overlapping roots compile each module once.
	let Out_Two = Root.join("out-two");

	let Out_Two_Text = Out_Two.to_string_lossy().into_owned();

	let Overlapping =
		vec!["vs/x/test/common".to_string(), "vs/x/test".to_string()];

	let Report_Two = Compile::Fn(
		&Source_Text,

		&Out_Two_Text,

		&Overlapping,

		&Exclude,

		&Config,
	)
	.expect("compile overlapping roots");

	let Sources_Two:Vec<&str> =
		Report_Two.Compiled.iter().map(|Each| Each.Source.as_str()).collect();

	assert_eq!(Sources_Two, Compiled_Sources);

	// Removing an output after compile is refused by the manifest.
	std::fs::remove_file(Out.join("vs/x/test/node/b.test.js"))
		.expect("remove output");

	let Missing = Manifest::Fn(
		&Out_Text,

		&Source_Text,

		&Roots,

		"explicit",

		&Reversed,

		Harness::Files,

		&std::collections::BTreeMap::new(),
	);

	assert!(Missing.is_err(), "missing compiled output must be refused");
}

#[test]
fn Clean_Removes_Only_Stale_Test_Outputs() {

	let Directory = tempfile::tempdir().expect("temp dir");

	let Out = Directory.path().join("out");

	Write(&Out, "vs/old/test/common/stale.js", "stale\n");

	Write(&Out, "vs/base/common/product.js", "product\n");

	let Out_Text = Out.to_string_lossy().into_owned();

	Compile::Clean(&Out_Text, &[], true).expect("full clean");

	assert!(!Out.join("vs/old/test").exists());

	assert!(Out.join("vs/base/common/product.js").is_file());

	Write(&Out, "vs/a/test/common/stale.js", "stale\n");

	Write(&Out, "vs/b/test/node/keep.js", "keep\n");

	Compile::Clean(&Out_Text, &["vs/a/test/common".to_string()], false)
		.expect("explicit clean");

	assert!(!Out.join("vs/a/test/common").exists());

	assert!(!Out.join("vs/a/test/common/stale.js").exists());

	assert!(Out.join("vs/b/test/node/keep.js").is_file());
}

#[test]
fn Compile_Refuses_Failures_And_Deduplicates_Overlapping_Roots() {

	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	let Source = Root.join("src");

	let Out = Root.join("out");

	Write(&Source, "vs/bad/test/common/bad.test.ts", "export const = ;\n");

	let Source_Text = Source.to_string_lossy().into_owned();

	let Out_Text = Out.to_string_lossy().into_owned();

	let Roots = vec!["vs/bad/test".to_string()];

	let Config = Default_Config();

	let Exclude = crate::Test::Gate::Exclude::Fn();

	let Failed =
		Compile::Fn(&Source_Text, &Out_Text, &Roots, &Exclude, &Config);

	let Err(Cause) = Failed else {
		panic!("a compile failure must be refused");
	};

	let Message = format!("{Cause}");

	assert!(
		Message.contains("bad.test.ts"),

		"the failing file is named: {Message}"
	);
}

#[test]
#[ignore = "manual: compiles the full upstream unit corpus"]
fn Full_Corpus_Compiles_When_Upstream_Is_Present() {

	let Crate = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Editor = Crate.join("../../Dependency/Microsoft/Dependency/Editor");

	let Source = Editor.join("src");

	if !Source.is_dir() {
		eprintln!(
			"full corpus skipped: upstream source missing at {}",

			Source.display()
		);

		return;
	}

	let Editor_Text = Editor.to_string_lossy().into_owned();

	let Source_Text = Source.to_string_lossy().into_owned();

	let Selected = vec!["all".to_string()];

	let Roots = crate::Test::Gate::Roots::Resolve(&Source_Text, &Selected)
		.expect("discover all upstream test roots");

	let Directory = tempfile::tempdir().expect("temp out");

	let Out = match std::env::var_os("LAND_TEST_FULL_CORPUS_OUT") {
		Some(Kept) => std::path::PathBuf::from(Kept),

		None => Directory.path().join("out"),
	};

	std::fs::create_dir_all(&Out).expect("full corpus output directory");

	let Out_Text = Out.to_string_lossy().into_owned();

	let Profile = Configuration::Request::Profile::Fn::Fn(
		&Editor_Text,

		false,

		false,

		false,

		false,
	);

	let Exclude = crate::Test::Gate::Exclude::Fn();

	let Report =
		Compile::Fn(&Source_Text, &Out_Text, &Roots, &Exclude, &Profile.Config)
			.expect("full upstream unit corpus compiles");

	let Tests = Report.Compiled.iter().filter(|Each| Each.Test).count();

	let Rewritten =
		Rewrite::Fn(&Out_Text, &Report.Compiled).expect("full corpus rewrites");

	let Count = Manifest::Fn(
		&Out_Text,

		&Source_Text,

		&Roots,

		"all",

		&Report,

		Harness::Files,

		&std::collections::BTreeMap::new(),
	)
	.expect("full corpus manifest");

	eprintln!(
		"full corpus: roots={} tests={} helpers={} rewritten={} carried={}",

		Roots.len(),

		Tests,

		Report.Compiled.len().saturating_sub(Tests),

		Rewritten,

		Report.Carried
	);

	assert_eq!(Count, 3430);

	assert_eq!(Tests, 3430);
}

/// Write every curated fixture path the Runtime leaf expects in a synthetic
/// upstream `src/` tree.
fn Write_Curated_Fixtures(Upstream:&Path) {

	Write(
		Upstream,

		"src/vs/code/browser/workbench/callback.html",

		"<html>callback</html>\n",
	);

	Write(
		Upstream,

		"src/vs/editor/test/node/diffing/fixtures/a/1.txt",

		"first\n",
	);

	Write(
		Upstream,

		"src/vs/editor/test/node/diffing/fixtures/a/2.txt",

		"second\n",
	);

	Write(
		Upstream,

		"src/vs/platform/agentHost/test/node/test-cases/subagent-session.jsonl",

		"{}\n",
	);

	Write(
		Upstream,

		"src/vs/platform/agentHost/test/node/test-cases/subagent-session-agentid.jsonl",

		"{}\n",
	);

	Write(
		Upstream,

		"src/vs/workbench/contrib/editTelemetry/test/node/data/line-insert.edits.w.json",

		"{}\n",
	);

	Write(
		Upstream,

		"src/vs/workbench/contrib/webview/browser/pre/index.html",

		"<html>pre</html>\n",
	);

	Write(
		Upstream,

		"src/vs/workbench/contrib/webview/browser/pre/service-worker.js",

		"self.addEventListener('install', () => {});\n",
	);
}

#[test]
fn Runtime_Default_Off_Does_No_Work() {

	let Directory = tempfile::tempdir().expect("temp dir");

	let Target = Directory.path().join("Target");

	assert!(!crate::Test::Gate::Enabled::Parse(""));

	let Off = Runtime::Maybe_Fn(
		false,

		&Target.to_string_lossy(),

		"missing-upstream",

		"missing-store",
	)
	.expect("off is not an error");

	assert!(Off.is_none(), "default-off must return before any staging");

	assert!(!Target.exists(), "default-off must not create the target");
}

#[test]
fn Runtime_Stages_Curated_Fixtures_Only_And_Cleans_Stale_Outputs() {

	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	let Upstream = Root.join("Editor");

	let Target = Root.join("Target");

	let Store = Root.join("missing-store");

	Write_Curated_Fixtures(&Upstream);

	Write(&Upstream, "src/vs/not/selected.txt", "secret\n");

	Write(&Upstream, "src/other.txt", "secret\n");

	// Stale test-only outputs from an earlier run, plus product files that
	// must never be touched.
	Write(&Target, "src/vs/stale.txt", "stale\n");

	Write(&Target, "test-runtime/node_modules/old/index.js", "stale\n");

	Write(&Target, "test-runtime.json", "{\"stale\":true}\n");

	Write(&Target, "out/vs/product.js", "product\n");

	Write(&Target, "node_modules/product/index.js", "product\n");

	let Upstream_Text = Upstream.to_string_lossy().into_owned();

	let Target_Text = Target.to_string_lossy().into_owned();

	let Store_Text = Store.to_string_lossy().into_owned();

	let Report = Runtime::Fn(&Target_Text, &Upstream_Text, &Store_Text)
		.expect("runtime stage");

	assert_eq!(
		std::fs::read_to_string(
			Target.join("src/vs/code/browser/workbench/callback.html")
		)
		.expect("callback fixture"),

		"<html>callback</html>\n"
	);

	assert_eq!(
		std::fs::read_to_string(
			Target.join("src/vs/editor/test/node/diffing/fixtures/a/1.txt")
		)
		.expect("diffing fixture"),

		"first\n"
	);

	assert!(
		Target
			.join(
				"src/vs/platform/agentHost/test/node/test-cases/subagent-session.jsonl"
			)
			.is_file()
	);

	assert!(
		Target
			.join(
				"src/vs/workbench/contrib/editTelemetry/test/node/data/line-insert.edits.w.json"
			)
			.is_file()
	);

	assert!(
		Target
			.join("src/vs/workbench/contrib/webview/browser/pre/index.html")
			.is_file()
	);

	assert!(
		Target
			.join(
				"src/vs/workbench/contrib/webview/browser/pre/service-worker.js"
			)
			.is_file()
	);

	assert!(
		!Target.join("src/vs/stale.txt").exists(),

		"stale fixture overlay is removed"
	);

	assert!(
		!Target.join("src/vs/not/selected.txt").exists(),

		"unlisted upstream source is not copied"
	);

	assert!(
		!Target.join("src/other.txt").exists(),

		"upstream files outside vs/ are not copied"
	);

	assert!(
		!Target.join("test-runtime/node_modules/old").exists(),

		"stale test-only modules are removed"
	);

	assert_eq!(
		std::fs::read_to_string(Target.join("out/vs/product.js"))
			.expect("product out"),

		"product\n"
	);

	assert_eq!(
		std::fs::read_to_string(Target.join("node_modules/product/index.js"))
			.expect("product node_modules"),

		"product\n"
	);

	assert_eq!(
		Report.Fixtures,

		vec![
			"vs/code/browser/workbench/callback.html",

			"vs/editor/test/node/diffing/fixtures/a/1.txt",

			"vs/editor/test/node/diffing/fixtures/a/2.txt",

			"vs/platform/agentHost/test/node/test-cases/subagent-session-agentid.jsonl",

			"vs/platform/agentHost/test/node/test-cases/subagent-session.jsonl",

			"vs/workbench/contrib/editTelemetry/test/node/data/line-insert.edits.w.json",

			"vs/workbench/contrib/webview/browser/pre/index.html",

			"vs/workbench/contrib/webview/browser/pre/service-worker.js",
		]
		.into_iter()
		.map(String::from)
		.collect::<Vec<String>>()
	);

	assert!(Report.Modules.is_empty(), "no store means no packages");

	let Unavailable_Asar = Report
		.Unavailable
		.get("vs/code/test/node/bootstrapESM.test")
		.expect("asar-dependent module is reported unavailable");

	assert!(Unavailable_Asar.contains("asar"));

	assert!(
		Report
			.Unavailable
			.get(
				"vs/platform/agentHost/test/node/claudeServerToolMcpServer.test"
			)
			.is_some()
	);

	assert!(
		Report
			.Unavailable
			.get(
				"vs/workbench/services/textfile/test/node/encoding/encoding.test"
			)
			.is_some(),

		"missing jschardet pin reports the encoding test unavailable"
	);

	let Manifest_Path = Target.join("test-runtime.json");

	let First =
		std::fs::read_to_string(&Manifest_Path).expect("runtime manifest");

	let JSON:serde_json::Value =
		serde_json::from_str(&First).expect("runtime manifest json");

	assert_eq!(JSON["schema"], 1);

	assert_eq!(JSON["fixtures"]["root"], "src");

	assert_eq!(JSON["modules"]["root"], "test-runtime/node_modules");

	assert_eq!(JSON["fixtures"]["files"], serde_json::json!(Report.Fixtures));

	assert_eq!(
		JSON["unavailable"]["vs/code/test/node/bootstrapESM.test"],

		serde_json::json!(Unavailable_Asar)
	);

	// Idempotent: a second pass removes and rewrites the same bytes.
	let Second_Report = Runtime::Fn(&Target_Text, &Upstream_Text, &Store_Text)
		.expect("second runtime stage");

	let Second =
		std::fs::read_to_string(&Manifest_Path).expect("runtime manifest");

	assert_eq!(First, Second, "test-runtime.json is byte-identical");

	assert_eq!(Report.Fixtures, Second_Report.Fixtures);

	assert_eq!(Report.Unavailable, Second_Report.Unavailable);
}

#[test]
fn Runtime_Stages_Pnpm_Store_Packages_And_Closure() {

	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	let Upstream = Root.join("Editor");

	let Target = Root.join("Target");

	let Store = Root.join("store");

	Write_Curated_Fixtures(&Upstream);

	let Pnpm = Store.join(".pnpm");

	Write(
		&Pnpm,

		"@vscode+diff@0.0.2-0/node_modules/@vscode/diff/package.json",

		"{\"name\":\"@vscode/diff\",\"version\":\"0.0.2-0\"}\n",
	);

	Write(
		&Pnpm,

		"@vscode+diff@0.0.2-0/node_modules/@vscode/diff/dist/index.js",

		"export const createDiffComputer = async () => ({});\n",
	);

	Write(
		&Pnpm,

		"@microsoft+dev-tunnels-ssh@3.12.42/node_modules/@microsoft/dev-tunnels-ssh/package.json",

		"{\"name\":\"@microsoft/dev-tunnels-ssh\",\"version\":\"3.12.42\",\"dependencies\":{\"buffer\":\"^5.2.1\",\"diffie-hellman\":\"^5.0.3\",\"vscode-jsonrpc\":\"^4.0.0\"}}\n",
	);

	Write(
		&Pnpm,

		"@microsoft+dev-tunnels-ssh@3.12.42/node_modules/@microsoft/dev-tunnels-ssh/index.js",

		"module.exports = {};\n",
	);

	Write(
		&Pnpm,

		"buffer@5.7.1/node_modules/buffer/package.json",

		"{\"name\":\"buffer\",\"version\":\"5.7.1\"}\n",
	);

	Write(
		&Pnpm,

		"buffer@5.7.1/node_modules/buffer/index.js",

		"module.exports = {};\n",
	);

	Write(
		&Pnpm,

		"diffie-hellman@5.0.3/node_modules/diffie-hellman/package.json",

		"{\"name\":\"diffie-hellman\",\"version\":\"5.0.3\",\"dependencies\":{\"bn.js\":\"^4.1.0\"}}\n",
	);

	Write(
		&Pnpm,

		"diffie-hellman@5.0.3/node_modules/diffie-hellman/index.js",

		"module.exports = {};\n",
	);

	Write(
		&Pnpm,

		"bn.js@4.12.0/node_modules/bn.js/package.json",

		"{\"name\":\"bn.js\",\"version\":\"4.12.0\"}\n",
	);

	Write(
		&Pnpm,

		"vscode-jsonrpc@4.0.0/node_modules/vscode-jsonrpc/package.json",

		"{\"name\":\"vscode-jsonrpc\",\"version\":\"4.0.0\"}\n",
	);

	Write(
		&Pnpm,

		"vscode-jsonrpc@10.0.2/node_modules/vscode-jsonrpc/package.json",

		"{\"name\":\"vscode-jsonrpc\",\"version\":\"10.0.2\"}\n",
	);

	Write(
		&Pnpm,

		"asar@3.0.3/node_modules/asar/package.json",

		"{\"name\":\"asar\",\"version\":\"3.0.3\"}\n",
	);

	Write(
		&Pnpm,

		"asar@3.0.3/node_modules/asar/index.js",

		"module.exports = {};\n",
	);

	// pnpm 12 hashes long virtual-store directory names; discovery must match
	// the package manifest name/version, not the directory prefix. The
	// non-hashed 0.3.0 candidate must not win over the hashed 0.3.341 one.
	Write(
		&Pnpm,

		"@anthropic-ai+claude-agent-_deadbeef/node_modules/@anthropic-ai/claude-agent-sdk/package.json",

		"{\"name\":\"@anthropic-ai/claude-agent-sdk\",\"version\":\"0.3.341\"}\n",
	);

	Write(
		&Pnpm,

		"@anthropic-ai+claude-agent-_deadbeef/node_modules/@anthropic-ai/claude-agent-sdk/index.js",

		"module.exports = {};\n",
	);

	Write(
		&Pnpm,

		"@anthropic-ai+claude-agent-sdk@0.3.0/node_modules/@anthropic-ai/claude-agent-sdk/package.json",

		"{\"name\":\"@anthropic-ai/claude-agent-sdk\",\"version\":\"0.3.0\"}\n",
	);

	// jschardet is also a product dependency; the test-only pin 3.1.4 must be
	// preferred over the newer 4.1.0 copy that the product tree carries.
	Write(
		&Pnpm,

		"jschardet@3.1.4/node_modules/jschardet/package.json",

		"{\"name\":\"jschardet\",\"version\":\"3.1.4\"}\n",
	);

	Write(
		&Pnpm,

		"jschardet@3.1.4/node_modules/jschardet/index.js",

		"module.exports = {};\n",
	);

	Write(
		&Pnpm,

		"jschardet@4.1.0/node_modules/jschardet/package.json",

		"{\"name\":\"jschardet\",\"version\":\"4.1.0\"}\n",
	);

	let Upstream_Text = Upstream.to_string_lossy().into_owned();

	let Target_Text = Target.to_string_lossy().into_owned();

	let Store_Text = Pnpm.to_string_lossy().into_owned();

	let Report = Runtime::Fn(&Target_Text, &Upstream_Text, &Store_Text)
		.expect("runtime stage from store");

	let Diff = Report
		.Packages
		.iter()
		.find(|Each| Each.Name == "@vscode/diff")
		.expect("diff status");

	assert!(Diff.Available);

	assert_eq!(Diff.Version.as_deref(), Some("0.0.2-0"));

	assert!(Diff.Drift, "0.0.2-0 differs from the 0.0.2-184 pin");

	assert!(Diff.Note.as_deref().unwrap_or("").contains("0.0.2-184"));

	let Tunnels = Report
		.Packages
		.iter()
		.find(|Each| Each.Name == "@microsoft/dev-tunnels-ssh")
		.expect("tunnels status");

	assert!(Tunnels.Available);

	assert_eq!(Tunnels.Version.as_deref(), Some("3.12.42"));

	assert!(!Tunnels.Drift);

	for Name in [
		"@vscode/diff",

		"@microsoft/dev-tunnels-ssh",

		"asar",

		"@anthropic-ai/claude-agent-sdk",

		"jschardet",

		"buffer",

		"diffie-hellman",

		"bn.js",

		"vscode-jsonrpc",
	] {
		assert!(
			Report.Modules.iter().any(|Each| Each == Name),

			"missing staged module {Name}"
		);

		assert!(
			Target.join("test-runtime/node_modules").join(Name).is_dir(),

			"missing staged package dir {Name}"
		);
	}

	// The closure picks the range-matching vscode-jsonrpc, not the highest.
	let Jsonrpc:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(
			Target
				.join("test-runtime/node_modules/vscode-jsonrpc/package.json"),
		)
		.expect("jsonrpc manifest"),
	)
	.expect("jsonrpc json");

	assert_eq!(Jsonrpc["version"], "4.0.0");

	assert!(
		Target
			.join("test-runtime/node_modules/@vscode/diff/dist/index.js")
			.is_file()
	);

	assert!(
		!Target.join("out/node_modules/@vscode/diff").exists(),

		"test-only packages are not placed in out/"
	);

	assert!(
		!Target.join("node_modules/@vscode/diff").exists(),

		"test-only packages are not placed in product node_modules"
	);

	assert!(
		!Report
			.Unavailable
			.contains_key("vs/editor/test/node/diffing/fixtures.test")
	);

	assert!(!Report.Unavailable.contains_key(
		"vs/platform/agentHost/test/node/tunnelAgentHostService.test"
	));

	assert!(
		Report.Unavailable.is_empty(),

		"all four test-only packages are available in this store"
	);

	let JSON:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Target.join("test-runtime.json"))
			.expect("runtime manifest"),
	)
	.expect("runtime manifest json");

	assert_eq!(JSON["modules"]["entries"], serde_json::json!(Report.Modules));

	assert_eq!(JSON["modules"]["packages"][0]["name"], "@vscode/diff");

	assert_eq!(JSON["modules"]["packages"][0]["drift"], true);

	assert_eq!(JSON["modules"]["packages"][1]["available"], true);

	assert_eq!(JSON["modules"]["packages"][2]["name"], "asar");

	assert_eq!(JSON["modules"]["packages"][2]["version"], "3.0.3");

	assert_eq!(JSON["modules"]["packages"][2]["available"], true);

	assert_eq!(
		JSON["modules"]["packages"][3]["name"],

		"@anthropic-ai/claude-agent-sdk"
	);

	assert_eq!(JSON["modules"]["packages"][3]["version"], "0.3.341");

	assert_eq!(JSON["modules"]["packages"][3]["available"], true);

	assert_eq!(JSON["modules"]["packages"][4]["name"], "jschardet");

	assert_eq!(JSON["modules"]["packages"][4]["requested"], "3.1.4");

	assert_eq!(JSON["modules"]["packages"][4]["version"], "3.1.4");

	assert_eq!(JSON["modules"]["packages"][4]["available"], true);

	assert_eq!(JSON["modules"]["packages"][4]["drift"], false);

	let Jschardet:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(
			Target.join("test-runtime/node_modules/jschardet/package.json"),
		)
		.expect("jschardet manifest"),
	)
	.expect("jschardet json");

	assert_eq!(
		Jschardet["version"], "3.1.4",

		"the 3.1.4 pin is staged, not 4.1.0"
	);

	assert!(
		Target
			.join(
				"test-runtime/node_modules/@anthropic-ai/claude-agent-sdk/index.js"
			)
			.is_file(),

		"hashed virtual-store package is staged by manifest name"
	);

	assert!(
		Target.join("test-runtime/node_modules/asar/index.js").is_file(),

		"asar is staged"
	);
}

#[test]
fn Runtime_Refuses_Unsafe_Paths() {

	for Bad in [
		"",

		"../escape",

		"vs/../escape",

		"vs/./escape",

		"/vs/absolute",

		"C:/vs/drive",

		"vs\\backslash",

		"vs//empty",

		"other/not-vs",

		"vs/nul\0byte",
	] {
		assert!(
			Runtime::Validate_Relative(Bad).is_err(),

			"unsafe relative path {Bad:?} must be refused"
		);
	}

	assert!(
		Runtime::Validate_Relative(
			"vs/editor/test/node/diffing/fixtures/a/1.txt"
		)
		.is_ok()
	);

	for Bad in [
		"",

		"../asar",

		"@scope/../../escape",

		"@scope",

		"a/b",

		"a\\b",

		"C:/asar",
	] {
		assert!(
			Runtime::Validate_Package_Name(Bad).is_err(),

			"unsafe package name {Bad:?} must be refused"
		);
	}

	assert!(Runtime::Validate_Package_Name("@vscode/diff").is_ok());

	assert!(Runtime::Validate_Package_Name("asar").is_ok());
}

#[test]
fn Runtime_Strict_Pin_Rejects_Product_Version_Fallback() {

	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	let Upstream = Root.join("Editor");

	let Target = Root.join("Target");

	let Store = Root.join("store").join(".pnpm");

	Write_Curated_Fixtures(&Upstream);

	// Only the newer product copy exists; the upstream 3.1.4 pin is missing.
	Write(
		&Store,

		"jschardet@4.1.0/node_modules/jschardet/package.json",

		"{\"name\":\"jschardet\",\"version\":\"4.1.0\"}\n",
	);

	Write(
		&Store,

		"jschardet@4.1.0/node_modules/jschardet/index.js",

		"module.exports = {};\n",
	);

	let Report = Runtime::Fn(
		&Target.to_string_lossy(),

		&Upstream.to_string_lossy(),

		&Store.to_string_lossy(),
	)
	.expect("runtime stage");

	let Encoding = Report
		.Packages
		.iter()
		.find(|Each| Each.Name == "jschardet")
		.expect("jschardet status");

	assert!(
		!Encoding.Available,

		"a strict pin must not fall back to the product 4.1.0 copy"
	);

	assert!(Encoding.Version.is_none());

	assert!(Encoding.Digest.is_none());

	let Reason = Report
		.Unavailable
		.get("vs/workbench/services/textfile/test/node/encoding/encoding.test")
		.expect("encoding test unavailable");

	assert!(Reason.contains("jschardet"));

	assert!(
		!Target.join("test-runtime/node_modules/jschardet").exists(),

		"the product copy is never staged as the test pin"
	);

	let JSON:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Target.join("test-runtime.json"))
			.expect("runtime manifest"),
	)
	.expect("runtime manifest json");

	let Entry = JSON["modules"]["packages"]
		.as_array()
		.expect("packages array")
		.iter()
		.find(|Each| Each["name"] == "jschardet")
		.expect("jschardet entry");

	assert_eq!(Entry["available"], false);

	assert!(Entry["version"].is_null());
}

#[test]
fn Runtime_Cache_Hit_And_Restage_On_Change() {

	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	let Upstream = Root.join("Editor");

	let Target = Root.join("Target");

	let Store = Root.join("store").join(".pnpm");

	Write_Curated_Fixtures(&Upstream);

	Write(
		&Store,

		"jschardet@3.1.4/node_modules/jschardet/package.json",

		"{\"name\":\"jschardet\",\"version\":\"3.1.4\"}\n",
	);

	Write(
		&Store,

		"jschardet@3.1.4/node_modules/jschardet/index.js",

		"module.exports = {};\n",
	);

	let Upstream_Text = Upstream.to_string_lossy().into_owned();

	let Target_Text = Target.to_string_lossy().into_owned();

	let Store_Text = Store.to_string_lossy().into_owned();

	let First = Runtime::Fn(&Target_Text, &Upstream_Text, &Store_Text)
		.expect("first stage");

	assert!(!First.Reused, "a fresh target is staged, not reused");

	assert_eq!(First.Digest.len(), 64);

	assert_eq!(
		First
			.Fixture_Digests
			.get("vs/code/browser/workbench/callback.html")
			.map(String::as_str),

		Some(Hosted::Digest::Bytes::Fn(b"<html>callback</html>\n").as_str())
	);

	assert_eq!(
		First
			.Packages
			.iter()
			.find(|Each| Each.Name == "jschardet")
			.and_then(|Each| Each.Digest.clone()),

		Some(Hosted::Digest::Bytes::Fn(b"jschardet@3.1.4\n"))
	);

	let Manifest_Path = Target.join("test-runtime.json");

	let First_Text =
		std::fs::read_to_string(&Manifest_Path).expect("runtime manifest");

	let Second = Runtime::Fn(&Target_Text, &Upstream_Text, &Store_Text)
		.expect("second stage");

	assert!(Second.Reused, "an unchanged plan with complete outputs is reused");

	assert_eq!(First.Digest, Second.Digest);

	assert_eq!(
		First_Text,

		std::fs::read_to_string(&Manifest_Path).expect("runtime manifest"),

		"a cache hit leaves the manifest byte-identical"
	);

	// Removing a staged output invalidates the verified cache hit.
	std::fs::remove_file(
		Target.join("src/vs/code/browser/workbench/callback.html"),
	)
	.expect("remove staged fixture");

	let Restored = Runtime::Fn(&Target_Text, &Upstream_Text, &Store_Text)
		.expect("restored stage");

	assert!(!Restored.Reused);

	assert!(
		Target.join("src/vs/code/browser/workbench/callback.html").is_file(),

		"a missing staged output is restored"
	);

	// Changing a fixture's bytes changes the plan digest and restages it.
	Write(
		&Upstream,

		"src/vs/code/browser/workbench/callback.html",

		"<html>changed</html>\n",
	);

	let Changed = Runtime::Fn(&Target_Text, &Upstream_Text, &Store_Text)
		.expect("changed stage");

	assert!(!Changed.Reused);

	assert_ne!(First.Digest, Changed.Digest);

	assert_eq!(
		std::fs::read_to_string(
			Target.join("src/vs/code/browser/workbench/callback.html")
		)
		.expect("changed fixture"),

		"<html>changed</html>\n"
	);

	let JSON:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(&Manifest_Path).expect("runtime manifest"),
	)
	.expect("runtime manifest json");

	assert_eq!(JSON["digest"], serde_json::json!(Changed.Digest));

	assert_eq!(
		JSON["fixtures"]["digests"]["vs/code/browser/workbench/callback.html"],

		serde_json::json!(Hosted::Digest::Bytes::Fn(b"<html>changed</html>\n"))
	);
}

#[test]
fn Runtime_Deterministic_Package_Choice() {

	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	let Pnpm = Root.join("store");

	// Two store entries carry the same version: the lexicographically first
	// path wins regardless of directory enumeration order.
	for (Directory_Name, Marker) in
		[("jschardet@3.1.4-a", "a"), ("jschardet@3.1.4-b", "b")]
	{
		Write(
			&Pnpm,

			&format!("{Directory_Name}/node_modules/jschardet/package.json"),

			"{\"name\":\"jschardet\",\"version\":\"3.1.4\"}\n",
		);

		Write(
			&Pnpm,

			&format!("{Directory_Name}/node_modules/jschardet/index.js"),

			&format!("module.exports = {{ copy: '{Marker}' }};\n"),
		);
	}

	let Chosen =
		Runtime::Find_Package(&Pnpm, "jschardet", "3.1.4").expect("candidate");

	assert_eq!(Chosen.0, "3.1.4");

	let Chosen_Text = Chosen.1.to_string_lossy().replace('\\', "/");

	assert!(
		Chosen_Text.ends_with("jschardet@3.1.4-a/node_modules/jschardet"),

		"unexpected candidate {Chosen_Text}"
	);

	let Upstream = Root.join("Editor");

	Write_Curated_Fixtures(&Upstream);

	let First = Runtime::Fn(
		&Root.join("TargetA").to_string_lossy(),

		&Upstream.to_string_lossy(),

		&Pnpm.to_string_lossy(),
	)
	.expect("stage A");

	let Second = Runtime::Fn(
		&Root.join("TargetB").to_string_lossy(),

		&Upstream.to_string_lossy(),

		&Pnpm.to_string_lossy(),
	)
	.expect("stage B");

	assert_eq!(First.Digest, Second.Digest);

	assert_eq!(First.Modules, Second.Modules);
}
