//! Shared synthetic-tree helpers for the `TestBuild` integration cases.

use std::path::{Path, PathBuf};

/// Write one UTF-8 file below `Root`, creating parent directories.
pub fn Write(Root:&Path, Relative:&str, Text:&str) {

	let Path = Root.join(Relative);

	if let Some(Parent) = Path.parent() {
		std::fs::create_dir_all(Parent).expect("fixture dir");
	}

	std::fs::write(Path, Text).expect("fixture file");
}

/// The default product compiler config the synthetic tests build under.
pub fn Config() -> LibraryRest::Configuration::Request::Compiler::Struct {

	LibraryRest::Configuration::Request::Compiler::Struct::default()
}

/// Write every curated fixture path the runtime leaf expects under
/// `<Upstream>/src`.
pub fn Curated_Fixtures(Upstream:&Path) {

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

/// Write a small synthetic upstream `src/vs` test tree plus the curated
/// runtime fixtures; returns the synthetic Editor root.
pub fn Synthetic_Upstream(Root:&Path) -> PathBuf {

	let Upstream = Root.join("Editor");

	Curated_Fixtures(&Upstream);

	Write(
		&Upstream,

		"src/vs/x/test/common/a.test.ts",

		"import './a.css';\n\
		 export class A {\n\
		 \tstatic value = 1;\n\
		 \tstatic { A.value; }\n\
		 }\n",
	);

	Write(
		&Upstream,

		"src/vs/x/test/common/helper.ts",

		"export const H: number = 1;\n",
	);

	Write(&Upstream, "src/vs/x/test/common/a.css", "body { color: red; }\n");

	Write(&Upstream, "src/vs/x/test/common/fixtures/data.json", "{\"a\":1}\n");

	Write(
		&Upstream,

		"src/vs/x/test/common/fixtures/widget.tsx",

		"export const Widget = () => <div />;\n",
	);

	Write(
		&Upstream,

		"src/vs/x/test/common/skip.integrationTest.ts",

		"export const I: number = 1;\n",
	);

	Write(
		&Upstream,

		"src/vs/x/test/common/node_modules/pkg/x.test.ts",

		"export const N: number = 1;\n",
	);

	Upstream
}
