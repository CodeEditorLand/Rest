// Classification (task-160): build/asset staging selftest for the restored upstream github built-in (pinned upstream package/source, installed staging layout, telemetry facade and Node ESM import behavior). No Element source-body readers; keep as an asset/staging contract.
// Authored deterministic selftest for the restored upstream `github` built-in
// staging shape:
//   - the pinned upstream manifest/source is an ESM package whose `auth.ts`
//     loads the host-provided `@vscode/internal-github` through
//     `createRequire(import.meta.url)`;
//   - the authored telemetry compatibility facade exposes the named
//     `TelemetryReporter` export (and the default export) over the installed
//     0.9.x reporter implementation;
//   - a simulated `extensions/github/out/extension.js` in a `"type": "module"`
//     package imports the facade by name and receives the intercepted internal
//     GitHub module through Node's `Module._load`, without any real network,
//     authentication or credential access.
//
// Run: node Element/Rest/Test/Extension/github-esm-staging.selftest.mjs

import assert from "node:assert/strict";
import fs from "node:fs";
import Module from "node:module";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Land = path.resolve(Here, "../../../..");
const Rest = path.join(Land, "Element/Rest");
const UpstreamGitHub = path.join(
	Land,
	"Dependency/Microsoft/Dependency/Editor/extensions/github",
);

let Passed = 0;
function Check(Name, Function) {
	Function();
	Passed += 1;
	console.log(`  ok ${Name}`);
}

async function CheckAsync(Name, Function) {
	await Function();
	Passed += 1;
	console.log(`  ok ${Name}`);
}

Check("pinned github manifest is an ESM package with telemetry 1.x", () => {
	const Manifest = JSON.parse(
		fs.readFileSync(path.join(UpstreamGitHub, "package.json"), "utf8"),
	);
	assert.equal(Manifest.type, "module");
	assert.equal(Manifest.main, "./out/extension.js");
	assert.equal(
		Manifest.dependencies["@vscode/extension-telemetry"],
		"^1.0.0",
	);
	assert.equal(typeof Manifest.aiKey, "string");
	assert.ok(Manifest.aiKey.length > 0);
	assert.deepEqual(Manifest.enabledApiProposals, [
		"canonicalUriProvider",
		"chatSessionsProvider",
		"contribEditSessions",
		"contribShareMenu",
		"contribSourceControlHistoryItemMenu",
		"scmHistoryProvider",
		"shareProvider",
	]);
});

Check("pinned github sources use named telemetry and createRequire", () => {
	assert.match(
		fs.readFileSync(path.join(UpstreamGitHub, "src/auth.ts"), "utf8"),
		/createRequire\(import\.meta\.url\)\('@vscode\/internal-github'\)/,
	);
	assert.match(
		fs.readFileSync(path.join(UpstreamGitHub, "src/extension.ts"), "utf8"),
		/import \{ TelemetryReporter \} from '@vscode\/extension-telemetry';/,
	);
});

Check("installed telemetry 0.9.9 exposes only the default export", () => {
	const Installed = path.join(
		Rest,
		"node_modules/@vscode/extension-telemetry",
	);
	assert.equal(
		JSON.parse(
			fs.readFileSync(path.join(Installed, "package.json"), "utf8"),
		).version,
		"0.9.9",
	);
	const Reporter = fs.readFileSync(
		path.join(Installed, "dist/node/node/telemetryReporter.js"),
		"utf8",
	);
	assert.match(Reporter, /exports\.default = TelemetryReporter;/);
	assert.doesNotMatch(Reporter, /exports\.TelemetryReporter\s*=/);
});

Check("restored github is not in the BuiltIn exclusion family", () => {
	const Family = fs.readFileSync(
		path.join(Rest, "Configuration/Source/Exclude/Family.rs"),
		"utf8",
	);
	const Start = Family.indexOf('Identity:"BuiltIn"');
	assert.ok(Start >= 0, "BuiltIn family exists");
	const End = Family.indexOf('Identity:"Bootstrap"', Start);
	assert.ok(End > Start, "BuiltIn family ends before Bootstrap");
	assert.doesNotMatch(
		Family.slice(Start, End),
		/"\/extensions\/github"/,
		"github must not be excluded",
	);
	assert.match(Family.slice(Start, End), /"\/extensions\/copilot"/);
});

Check("staging source keeps ESM packages and writes the facade", () => {
	const Compile = fs.readFileSync(
		path.join(Rest, "Configuration/Source/Extension/Compile.rs"),
		"utf8",
	);
	assert.match(Compile, /fn Package_Is_Module\(Out:&Path\) -> bool/);
	assert.match(Compile, /if Package_Is_Module\(Out\)/);
	const Packages = fs.readFileSync(
		path.join(Rest, "Configuration/Source/Extension/Packages.rs"),
		"utf8",
	);
	assert.match(Packages, /Compatibility::Apply\(&Root\)/);
	assert.match(
		Packages,
		/Row\.Directory == "github"\s*&& Name == "@vscode\/extension-telemetry"/,
	);
});

const Temp = fs.mkdtempSync(path.join(os.tmpdir(), "land-github-staging-"));

try {
	const Extension = path.join(Temp, "extensions/github");
	const Facade = path.join(
		Extension,
		"node_modules/@vscode/extension-telemetry",
	);
	const Vendor = path.join(Facade, "vendor");

	fs.mkdirSync(path.join(Vendor, "dist/node/node"), { recursive: true });
	fs.mkdirSync(path.join(Extension, "out"), { recursive: true });

	fs.writeFileSync(
		path.join(Extension, "package.json"),
		JSON.stringify({
			main: "./out/extension.js",
			name: "github",
			publisher: "vscode",
			type: "module",
			version: "0.0.1",
		}),
	);

	fs.copyFileSync(
		path.join(
			Rest,
			"Configuration/Source/Extension/Packages/Compatibility/Manifest.json",
		),
		path.join(Facade, "package.json"),
	);
	fs.copyFileSync(
		path.join(
			Rest,
			"Configuration/Source/Extension/Packages/Compatibility/Telemetry.cjs",
		),
		path.join(Facade, "index.cjs"),
	);

	fs.writeFileSync(
		path.join(Vendor, "package.json"),
		JSON.stringify({
			main: "./dist/node/node/telemetryReporter.js",
			name: "@vscode/extension-telemetry",
			version: "0.9.9",
		}),
	);
	fs.writeFileSync(
		path.join(Vendor, "dist/node/node/telemetryReporter.js"),
		"class TelemetryReporter { constructor(key) { this.key = key; } }\n" +
			"exports.default = TelemetryReporter;\n",
	);

	fs.writeFileSync(
		path.join(Extension, "out/extension.js"),
		[
			'import { TelemetryReporter } from "@vscode/extension-telemetry";',
			'import { createRequire } from "node:module";',
			'const internal = createRequire(import.meta.url)("@vscode/internal-github");',
			"export const Reporter = TelemetryReporter;",
			"export const Internal = internal;",
			"export const URL = import.meta.url;",
			"",
		].join("\n"),
	);

	await CheckAsync(
		"facade exposes named and default TelemetryReporter over vendored 0.9.x",
		async () => {
			const Required = Module.createRequire(
				path.join(Extension, "out/extension.js"),
			)("@vscode/extension-telemetry");
			assert.equal(typeof Required.TelemetryReporter, "function");
			assert.equal(typeof Required.default, "function");
			assert.equal(Required.TelemetryReporter, Required.default);
			assert.equal(
				new Required.TelemetryReporter("connection").key,
				"connection",
			);
		},
	);

	const FakeGitHub = {
		GitHubError: class GitHubError extends Error {},
		getClient() {
			throw new Error("selftest must not request a real client");
		},
	};

	const OriginalLoad = Module._load;
	Module._load = function (Request, Parent, IsMain) {
		if (Request === "@vscode/internal-github") {
			return FakeGitHub;
		}
		return OriginalLoad.call(this, Request, Parent, IsMain);
	};
	try {
		await CheckAsync(
			"type-module extension imports named TelemetryReporter and intercepted internal GitHub",
			async () => {
				const Loaded = await import(
					pathToFileURL(path.join(Extension, "out/extension.js")).href
				);
				assert.equal(typeof Loaded.Reporter, "function");
				assert.equal(new Loaded.Reporter("key").key, "key");
				assert.equal(Loaded.Internal, FakeGitHub);
				assert.match(
					Loaded.URL,
					/\/extensions\/github\/out\/extension\.js$/,
				);
			},
		);
	} finally {
		Module._load = OriginalLoad;
	}
} finally {
	fs.rmSync(Temp, { force: true, recursive: true });
}

console.log(`github-esm-staging.selftest: ${Passed} checks passed`);
