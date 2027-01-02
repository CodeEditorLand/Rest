#!/usr/bin/env node
// Element/Rest/Test/Rewrite/Polyfill/FileProtocolMIME.selftest.mjs
//
// Behaviour selftest for FileProtocolShim.inferMIMEType over the generated
// Common Hosted::MIME bare lookup plus Rest's single `ts` HTTP override.
// Requires the generated Common projection first: cargo build -p Common
// (Common Build writes Element/Common/TypeScript/Generated/MIME.ts).
//
// Usage: node Element/Rest/Test/Rewrite/Polyfill/FileProtocolMIME.selftest.mjs
import fs from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Rest = path.resolve(Here, "../../..");
const Common = path.resolve(Rest, "../Common");
const GeneratedPath = path.join(
	Common,
	"TypeScript/Generated/MIME.ts",
);
const FileProtocolPath = path.join(
	Rest,
	"Configuration/Source/Rewrite/Polyfill/FileProtocol.ts",
);

let Failures = 0;
function Check(Name, Condition, Detail) {
	if (Condition) {
		console.log(`ok   ${Name}`);
	} else {
		Failures++;
		console.log(`FAIL ${Name}${Detail ? ": " + Detail : ""}`);
	}
}

if (!fs.existsSync(GeneratedPath)) {
	console.error(
		`missing generated ${GeneratedPath}; run: cargo build -p Common`,
	);
	process.exit(2);
}

const Temp = fs.mkdtempSync(path.join(os.tmpdir(), "land-file-protocol-mime-"));

try {
	const GeneratedModulePath = path.join(Temp, "MIME.mjs");
	fs.writeFileSync(
		GeneratedModulePath,
		stripTypeScriptTypes(fs.readFileSync(GeneratedPath, "utf8")),
	);
	const Generated = await import(pathToFileURL(GeneratedModulePath).href);

	Check(
		"generated lookup includes canonical cjs",
		Generated.BareMIMEOf("CJS") === "application/javascript",
		String(Generated.BareMIMEOf("CJS")),
	);
	Check(
		"generated lookup strips charset for webmanifest",
		Generated.BareMIMEOf(".webmanifest") === "application/manifest+json",
		String(Generated.BareMIMEOf(".webmanifest")),
	);
	Check(
		"generated lookup leaves ts to Rest override",
		Generated.BareMIMEOf("ts") === undefined,
		String(Generated.BareMIMEOf("ts")),
	);

	let Source = stripTypeScriptTypes(
		fs.readFileSync(FileProtocolPath, "utf8"),
	);
	const Replacements = [
		[
			/import \{ BareMIMEOf \} from "[^"]+";/,
			`import { BareMIMEOf } from ${JSON.stringify(pathToFileURL(GeneratedModulePath).href)};`,
		],
		[
			/import DecodeBase64 from "[^"]+";/,
			"const DecodeBase64 = (Value) => Value;",
		],
		[
			/import EncodeBytesBase64 from "[^"]+";/,
			'const EncodeBytesBase64 = () => "";',
		],
		[
			/import Channel from "[^"]+";/,
			"const Channel = new Proxy({}, { get: (_Target, Key) => String(Key) });",
		],
		[
			/import \{ Claim \} from "[^"]+";/,
			"const Claim = () => false;",
		],
		[
			/import \{ Invoke as invokeTauri \} from "[^"]+";/,
			"const invokeTauri = async () => undefined;",
		],
	];

	for (const [Pattern, Replacement] of Replacements) {
		if (!Pattern.test(Source)) {
			throw new Error(`FileProtocol import shape changed: ${Pattern}`);
		}
		Source = Source.replace(Pattern, Replacement);
	}

	const FileProtocolModulePath = path.join(Temp, "FileProtocol.mjs");
	fs.writeFileSync(FileProtocolModulePath, Source);
	const { FileProtocolShim } = await import(
		pathToFileURL(FileProtocolModulePath).href,
	);
	const InferMIMEType = FileProtocolShim.inferMIMEType;

	const Cases = [
		["app.cjs", "application/javascript"],
		["app.js", "application/javascript"],
		["app.mjs", "application/javascript"],
		["styles.css", "text/css"],
		["index.html", "text/html"],
		["IMAGE.PNG", "image/png"],
		["README.MD", "text/markdown"],
		["data.json", "application/json"],
		["module.wasm", "application/wasm"],
		["app.ts", "application/typescript"],
		["site.webmanifest", "application/manifest+json"],
		["font.woff2", "font/woff2"],
		["unknown.unknownext", "application/octet-stream"],
		["no-extension", "application/octet-stream"],
		["trailing.", "application/octet-stream"],
		["app.tsx", "application/octet-stream"],
	];

	for (const [Path, Expected] of Cases) {
		const Actual = InferMIMEType(Path);
		Check(`inferMIMEType(${Path}) -> ${Expected}`, Actual === Expected, Actual);
	}
} finally {
	fs.rmSync(Temp, { force: true, recursive: true });
}

if (Failures > 0) {
	console.error(`FileProtocol MIME selftest failed: ${Failures}`);
	process.exit(1);
}
