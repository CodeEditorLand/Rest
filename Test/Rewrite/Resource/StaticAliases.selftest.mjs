#!/usr/bin/env node
// Element/Rest/Test/Rewrite/Resource/StaticAliases.selftest.mjs
//
// Authored selftest for Rewrite::Pass::Static (the build-time rewrite that
// teaches the compiled Node web client server to serve the origin-root
// `/Static/*` layout the bundled shell and Rest's worker/iframe rewrites use).
// It needs no cargo build:
//
//   1. checks the Rust pass source still carries the anchor and injection;
//   2. exercises `Rewrite/Static/Alias.ts` on every observed 404 URL and the
//      tree aliases Maintain's Serve.mjs serves;
//   3. when a compiled upstream webClientServer.js is given (or exists in
//      Target), applies the same literal injection to a temp copy, runs
//      `node --check` on it, and asserts the second pass is a no-op.
//
// Usage:
//   node Element/Rest/Test/Rewrite/Resource/StaticAliases.selftest.mjs
//   node Element/Rest/Test/Rewrite/Resource/StaticAliases.selftest.mjs <compiled-webClientServer.js>

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Rest = path.resolve(Here, "../../..");
const AliasSource = path.join(
	Rest,
	"Configuration/Source/Rewrite/Static/Alias.ts",
);
const FilesSource = path.join(
	Rest,
	"Configuration/Source/Rewrite/Pass/Static/Files.rs",
);
const MarkerSource = path.join(
	Rest,
	"Configuration/Source/Rewrite/Pass/Static/Marker.rs",
);

const Marker = "/* LAND_STATIC_ALIASES */";

let Failures = 0;
function Check(Name, Condition, Detail) {
	if (Condition) {
		console.log(`ok   ${Name}`);
	} else {
		Failures++;
		console.log(`FAIL ${Name}${Detail ? ": " + Detail : ""}`);
	}
}

const Files = fs.readFileSync(FilesSource, "utf8");
const MarkerRust = fs.readFileSync(MarkerSource, "utf8");
Check(
	"pass marker matches the rewritten module marker",
	MarkerRust.includes(`"${Marker}"`),
);
for (const Line of [
	'"handle(req, res, parsedUrl, pathname)"',
	'"try {"',
	"const LandStaticPath = ResolveStaticPath(pathname);",
	"return this._handleStatic(req, res, LandStaticPath);",
	'Compiled!("Static", "Alias")',
]) {
	Check(`Rust pass carries ${Line}`, Files.includes(Line));
}

const { ResolveStaticPath } = await import(pathToFileURL(AliasSource).href);
const Cases = [
	[
		"/Static/Application/vs/workbench/services/extensions/worker/webWorkerExtensionHostIframe.html",
		"/out/vs/workbench/services/extensions/worker/webWorkerExtensionHostIframe.html",
	],
	[
		"/Static/Application/vs/editor/common/services/editorWebWorkerMain.js",
		"/out/vs/editor/common/services/editorWebWorkerMain.js",
	],
	[
		"/Static/Application/extensions/theme-seti/package.json",
		"/extensions/theme-seti/package.json",
	],
	[
		"/Static/Application/extensions.manifest.json",
		"/extensions.manifest.json",
	],
	["/Static/Application/product.json", "/product.json"],
	["/Static/Application/package.json", "/package.json"],
	[
		"/Static/Application/resources/server/favicon.ico",
		"/resources/server/favicon.ico",
	],
	[
		"/Static/Application/node_modules/vsda/rust/web/vsda.js",
		"/node_modules/vsda/rust/web/vsda.js",
	],
	[
		"/Static/Application/node_modules.asar/@xterm/xterm/lib/xterm.js",
		"/node_modules.asar/@xterm/xterm/lib/xterm.js",
	],
	["/Static/Application/other.js", "/out/other.js"],
	["/Static/extensions.manifest.json", "/extensions.manifest.json"],
	[
		"/Static/extensions/theme-seti/icons/seti.woff",
		"/extensions/theme-seti/icons/seti.woff",
	],
	[
		"/Static/node_modules/vsda/rust/web/vsda.js",
		"/node_modules/vsda/rust/web/vsda.js",
	],
	[
		"/Static/node_modules.asar/@xterm/xterm/lib/xterm.js",
		"/node_modules.asar/@xterm/xterm/lib/xterm.js",
	],
	["/Static/product.json", "/product.json"],
	["/oss-dev/static/out/vs/x.js", undefined],
	["/static/out/vs/x.js", undefined],
	["/", undefined],
	["/Static", undefined],
];

for (const [Input, Expected] of Cases) {
	const Actual = ResolveStaticPath(Input);
	Check(
		`alias ${Input}`,
		Actual === Expected,
		`got ${Actual}, expected ${Expected}`,
	);
}

const CompiledModule =
	process.argv[2] ??
	path.join(
		Rest,
		"Target/Microsoft/VSCode/out/vs/server/node/webClientServer.js",
	);

if (fs.existsSync(CompiledModule)) {
	const Original = fs.readFileSync(CompiledModule, "utf8");
	const Handle = Original.indexOf("handle(req, res, parsedUrl, pathname)");
	const TryAt = Original.indexOf("try {", Handle);
	Check(
		"compiled server has exactly one handle(...) anchor",
		Handle >= 0 && TryAt > Handle,
	);
	if (Handle >= 0 && TryAt > Handle) {
		const At = TryAt + "try {".length;
		const Injection =
			"\n\t\t\tconst LandStaticPath = ResolveStaticPath(pathname);\n" +
			"\t\t\tif (LandStaticPath) {\n" +
			"\t\t\t\treturn this._handleStatic(req, res, LandStaticPath);\n" +
			"\t\t\t}\n";
		const Resolver = stripTypeScriptTypes(
			fs.readFileSync(AliasSource, "utf8"),
		);
		const Apply = (Text) =>
			Text.includes(Marker)
				? Text
				: Marker +
					"\n" +
					Text.slice(0, At) +
					Injection +
					Text.slice(At) +
					(Text.endsWith("\n") ? "" : "\n") +
					Resolver +
					"\n";
		const Next = Apply(Original);
		Check(
			"rewrite stamps the marker once",
			Next.split(Marker).length - 1 === 1,
		);
		Check(
			"rewrite routes the handle method through ResolveStaticPath",
			Next.includes(Injection),
		);
		Check(
			"rewrite appends the compiled resolver",
			Next.includes("ResolveStaticPath ="),
		);
		const Temp = path.join(
			os.tmpdir(),
			`land-static-alias-selftest-${process.pid}.mjs`,
		);
		fs.writeFileSync(Temp, Next);
		try {
			execFileSync(process.execPath, ["--check", Temp], {
				stdio: "pipe",
			});
			Check("rewritten server module parses with node --check", true);
		} catch (Cause) {
			Check(
				"rewritten server module parses with node --check",
				false,
				String(Cause.stderr ?? Cause),
			);
		} finally {
			fs.rmSync(Temp, { force: true });
		}
		const Second = Apply(Next);
		Check(
			"second pass is a no-op once the marker is present",
			Second === Next,
		);
	}
} else {
	console.log(`skip compiled server not present at ${CompiledModule}`);
}

if (Failures > 0) {
	console.log(`\n${Failures} failure(s)`);
	process.exit(1);
}

console.log("\nStaticAliases selftest passed");
