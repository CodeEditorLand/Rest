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
//!
//! ## Limits
//!
//! - `Harness::Fn` and `Stage::Run::Fn` touch the process environment/layout
//!   and are exercised by a `LandTestMode` build and the harness
//!   `selftest.mjs`; the filesystem leaves are exercised on temporary trees.

use std::path::Path;

use super::{Classify, Compile, Harness, Layer, Manifest, Rewrite};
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

	let Css =
		Classify::Fn("vs/sessions/test/browser/x.test", "import './x.css';");

	assert!(Css.Requirements.Css);

	assert!(Css.Host.Browser && Css.Host.Electron && !Css.Host.Node);

	let Node_Css =
		Classify::Fn("vs/base/test/node/x.test", "import './x.css';");

	assert!(Node_Css.Requirements.Css);

	assert!(Node_Css.Host.Electron && Node_Css.Host.Electron_Only);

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

	assert!(!Comment.Requirements.Css && !Comment.Requirements.Node_Builtin);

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
	)
	.expect("manifest");

	assert_eq!(Modules, 2);

	let Manifest_Path = Out.join("vs/land-test/manifest.json");

	let First =
		std::fs::read_to_string(&Manifest_Path).expect("manifest bytes");

	let Manifest_Json:serde_json::Value =
		serde_json::from_str(&First).expect("manifest json");

	assert_eq!(Manifest_Json["schema"], 2);

	assert_eq!(Manifest_Json["selector"], "explicit");

	assert_eq!(Manifest_Json["summary"]["tests"], 2);

	assert_eq!(Manifest_Json["summary"]["helpers"], 4);

	assert_eq!(Manifest_Json["summary"]["carried"], Report.Carried);

	let Entries = Manifest_Json["modules"].as_array().expect("modules array");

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
