#!/usr/bin/env node
// Element/Rest/Test/Style/PayloadRuntimeGate.selftest.mjs
//
// Authored selftest for the stylesheets Rest appends to product CSS modules
// (`Rewrite::Shapes::Payload::Apply::Files`): every selector must be gated
// behind `html.land-runtime`, the class the workbench payloads add at boot.
// Browser unit tests never run those payloads, so they must keep upstream's
// layout and hit-testing geometry instead of the Tauri compositor hints.
//
//   node Element/Rest/Test/Style/PayloadRuntimeGate.selftest.mjs

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Rest = path.resolve(Here, "../..");

const Sheets = [
	[
		"EditorGPULayer.css",
		"/* __LAND_EDITOR_GPU_LAYER__ */",
		"html.land-runtime .monaco-editor",
	],
	[
		"TerminalGPULayer.css",
		"/* __LAND_TERMINAL_GPU_LAYER__ */",
		"html.land-runtime .xterm canvas",
	],
];

function stripComments(Css) {
	return Css.replace(/\/\*[\s\S]*?\*\//g, "");
}

for (const [Name, Marker, GatedSelector] of Sheets) {
	const File = path.join(Rest, "Configuration/Source/Rewrite/Style", Name);
	const Text = fs.readFileSync(File, "utf8");

	assert.ok(
		Text.includes(Marker),
		`${Name} keeps its append marker ${Marker}`,
	);
	assert.ok(
		Text.includes(GatedSelector),
		`${Name} keeps the runtime-gated selector ${GatedSelector}`,
	);

	const Css = stripComments(Text);
	const SelectorBlocks = [...Css.matchAll(/([^{}]+)\{[^{}]*\}/g)].map(
		(Match) => Match[1].trim(),
	);

	assert.ok(SelectorBlocks.length > 0, `${Name} has at least one rule`);

	for (const Selectors of SelectorBlocks) {
		for (const Selector of Selectors.split(",")
			.map((Each) => Each.trim())
			.filter(Boolean)) {
			assert.ok(
				Selector.startsWith("html.land-runtime "),
				`${Name} selector must be runtime-gated: ${Selector}`,
			);
		}
	}

	assert.ok(
		!Css.includes("html.land-runtime *"),
		`${Name} does not apply a blanket reset to every runtime element`,
	);

	assert.ok(
		!/^\s*(\.monaco-editor|\.xterm|\.terminal-)/m.test(Css),
		`${Name} carries no ungated product selector`,
	);
}

// The workbench page links the generated bundle, but the bundle must not be a
// CSS module under `out` that the unit-test renderer would preload twice.
const BundlePathSource = fs.readFileSync(
	path.join(Rest, "Configuration/Source/Server/Stylesheet/BundlePath.rs"),
	"utf8",
);

assert.ok(
	!BundlePathSource.includes(
		'join("vs/code/browser/workbench/workbench.css")',
	),
	"BundlePath no longer joins the generated bundle into the compiled tree",
);

assert.ok(
	BundlePathSource.includes('Parent.join("workbench.css")'),
	"BundlePath writes the bundle beside the compiled tree",
);

const StylesheetSource = fs.readFileSync(
	path.join(Rest, "Configuration/Source/Server/Stylesheet.rs"),
	"utf8",
);

assert.ok(
	StylesheetSource.includes("remove_file(&Legacy)"),
	"Stylesheet removes a stale in-tree bundle from additive rebuilds",
);

console.log("ok   PayloadRuntimeGate");
