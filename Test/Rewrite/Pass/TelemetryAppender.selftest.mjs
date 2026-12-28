#!/usr/bin/env node
// Element/Rest/Test/Rewrite/Pass/TelemetryAppender.selftest.mjs
//
// Authored selftest for Rewrite::Pass::Telemetry::Appender (the build-time
// rewrite that guards the compiled 1DS appender's pluginVersionString
// assignment and the promise returned by its async _withAIClient callback).
// It needs no cargo build:
//
//   1. extracts the four exact anchor/replacement strings from the authored
//      Rust module and checks they are non-empty and carry the expected shapes;
//   2. applies those exact strings to the real compiled 1dsAppender.js in
//      memory, asserting a marker-preserving rewrite, idempotence and
//      missing-anchor refusal;
//   3. executes the patched compiled module against a getter-only fake client
//      (sync and async paths) and proves no unhandledRejection occurs while
//      telemetry is still tracked; proves a setter client still receives the
//      version; proves a throwing setter/track is reported through the async
//      rejection handler rather than left unhandled.
//
// Usage: node Element/Rest/Test/Rewrite/Pass/TelemetryAppender.selftest.mjs

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Rest = path.resolve(Here, "../../..");
const RustSourcePath = path.join(
	Rest,
	"Configuration/Source/Rewrite/Pass/Telemetry/Appender.rs",
);
const CompiledCandidates = [
	path.join(
		Rest,
		"Target/Microsoft/VSCode/out/vs/platform/telemetry/common/1dsAppender.js",
	),
	path.resolve(
		Rest,
		"../../Target/debug/Static/Application/vs/platform/telemetry/common/1dsAppender.js",
	),
];

let Failures = 0;
function Check(Name, Condition, Detail) {
	if (Condition) {
		console.log(`ok   ${Name}`);
	} else {
		Failures++;
		console.log(`FAIL ${Name}${Detail ? ": " + Detail : ""}`);
	}
}

function ExtractConcat(Source, Name) {
	const Pattern = new RegExp(
		`const ${Name}:&str = concat!\\(([\\s\\S]*?)\\n\\);`,
	);
	const Match = Source.match(Pattern);
	if (!Match) {
		throw new Error(`Rust source is missing const ${Name}`);
	}
	const Parts = [...Match[1].matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((Each) =>
		JSON.parse(`"${Each[1]}"`),
	);
	return Parts.join("");
}

const Rust = fs.readFileSync(RustSourcePath, "utf8");
const Anchors = {
	LogFind: ExtractConcat(Rust, "Log_Find"),
	LogWith: ExtractConcat(Rust, "Log_With"),
	PromiseFind: ExtractConcat(Rust, "Promise_Find"),
	PromiseWith: ExtractConcat(Rust, "Promise_With"),
};

Check(
	"Rust Promise_Find is the exact emitted then-chain",
	Anchors.PromiseFind.includes(
		"\t\tthis._asyncAiCore.then((aiClient) => {\n",
	) &&
		Anchors.PromiseFind.includes("\t\t});\n") &&
		Anchors.PromiseFind.endsWith("\t\t});\n"),
);
Check(
	"Rust Promise_With appends a catch handler on the derived promise",
	Anchors.PromiseWith ===
		Anchors.PromiseFind.replace(
			"\t\t});\n",
			"\t\t}).catch((err) => {\n\t\t\tonUnexpectedError(err);\n\t\t\tconsole.error(err);\n\t\t});\n",
		),
);
Check(
	"Rust Log_Find is the unguarded pluginVersionString assignment plus track",
	Anchors.LogFind.includes(
		'aiClient.pluginVersionString = validatedData?.properties.version ?? "Unknown";',
	) && Anchors.LogFind.includes("aiClient.track({"),
);
Check(
	"Rust Log_With feature-detects the descriptor and keeps track",
	Anchors.LogWith.includes(
		'Object.getOwnPropertyDescriptor(target, "pluginVersionString")',
	) &&
		Anchors.LogWith.includes("descriptor.writable === true") &&
		Anchors.LogWith.includes('typeof descriptor.set === "function"') &&
		Anchors.LogWith.includes("Object.isExtensible(aiClient)") &&
		Anchors.LogWith.includes("} catch {") &&
		Anchors.LogWith.includes("aiClient.track({"),
);
Check(
	"Rust Log_With no longer contains the unguarded assignment",
	!Anchors.LogWith.includes(
		'aiClient.pluginVersionString = validatedData?.properties.version ?? "Unknown";',
	),
);
Check(
	"Rust Guard has AlreadyPresent and Absent branches",
	Rust.includes("Outcome::AlreadyPresent") &&
		Rust.includes("Outcome::Absent"),
);

function ApplyGuard(Text) {
	const PromisePresent = Text.includes(Anchors.PromiseFind);
	const LogPresent = Text.includes(Anchors.LogFind);
	if (!PromisePresent && !LogPresent) {
		return Text.includes(Anchors.PromiseWith) &&
			Text.includes(Anchors.LogWith)
			? { Status: "AlreadyPresent", Text }
			: { Status: "Absent", Text };
	}
	let Next = Text;
	if (PromisePresent)
		Next = Next.replace(Anchors.PromiseFind, () => Anchors.PromiseWith);
	if (LogPresent) Next = Next.replace(Anchors.LogFind, () => Anchors.LogWith);
	return { Status: "Rewritten", Text: Next };
}

const MissingAnchor = "const unrelated = true;\n";
const MissingResult = ApplyGuard(MissingAnchor);
Check(
	"missing-anchor text is Absent and unchanged",
	MissingResult.Status === "Absent" && MissingResult.Text === MissingAnchor,
);
const PartialInput = `const prefix = true;\n${Anchors.LogFind}const suffix = true;\n`;
const PartialResult = ApplyGuard(PartialInput);
Check(
	"only the present anchor is rewritten on a partial module",
	PartialResult.Status === "Rewritten" &&
		!PartialResult.Text.includes(Anchors.LogFind) &&
		PartialResult.Text.includes(Anchors.LogWith) &&
		!PartialResult.Text.includes(Anchors.PromiseWith) &&
		PartialResult.Text.includes("const prefix = true;") &&
		PartialResult.Text.includes("const suffix = true;"),
);

const CompiledPath = CompiledCandidates.find((Candidate) =>
	fs.existsSync(Candidate),
);
let Compiled = "";
let Patched = "";
if (CompiledPath) {
	Compiled = fs.readFileSync(CompiledPath, "utf8");
	const OriginalResult = ApplyGuard(Compiled);
	if (OriginalResult.Status === "Rewritten") {
		Patched = OriginalResult.Text;
		Check(
			"real compiled appender has exactly one promise anchor",
			Compiled.split(Anchors.PromiseFind).length - 1 === 1,
		);
		Check(
			"real compiled appender has exactly one log anchor",
			Compiled.split(Anchors.LogFind).length - 1 === 1,
		);
		Check(
			"rewrite keeps the module marker",
			Compiled.startsWith("/* LAND_TELEMETRY_ENDPOINT_BLOCKED */") ===
				Patched.startsWith("/* LAND_TELEMETRY_ENDPOINT_BLOCKED */"),
		);
		Check(
			"rewrite installs both guarded shapes",
			Patched.includes(Anchors.PromiseWith) &&
				Patched.includes(Anchors.LogWith),
		);
		Check(
			"rewrite removes both original anchors",
			!Patched.includes(Anchors.PromiseFind) &&
				!Patched.includes(Anchors.LogFind),
		);
		const SecondResult = ApplyGuard(Patched);
		Check(
			"second pass is AlreadyPresent and byte-identical",
			SecondResult.Status === "AlreadyPresent" &&
				SecondResult.Text === Patched,
		);
	} else if (OriginalResult.Status === "AlreadyPresent") {
		Patched = Compiled;
		console.log(
			"note compiled appender is already guarded; using it for runtime checks",
		);
	} else {
		Check(
			"real compiled appender has either original or guarded anchors",
			false,
			CompiledPath,
		);
	}
} else {
	console.log(
		`skip compiled-module check (absent: ${CompiledCandidates[0]})`,
	);
}

function LoadAppender(Source, Overrides = {}) {
	const Stripped = Source.replace(/^import .*$/gm, "")
		.replace(
			/export function applyEnvelopeDefaults/g,
			"function applyEnvelopeDefaults",
		)
		.replace(
			/export class AbstractOneDataSystemAppender/g,
			"class AbstractOneDataSystemAppender",
		);
	const Factory = new Function(
		"onUnexpectedError",
		"validateTelemetryData",
		"mixin",
		"isWeb",
		"importAMDNodeModule",
		`"use strict";\n${Stripped}\nreturn AbstractOneDataSystemAppender;`,
	);
	return Factory(
		Overrides.onUnexpectedError ?? (() => {}),
		Overrides.validateTelemetryData ??
			((Data) => ({
				measurements: Data?.measurements ?? {},
				properties: Data?.properties ?? {},
			})),
		Overrides.mixin ??
			((Left, Right) => Object.assign({}, Left ?? {}, Right ?? {})),
		false,
		undefined,
	);
}

const Tick = async () => {
	await new Promise((Resolve) => setImmediate(Resolve));
	await new Promise((Resolve) => setTimeout(Resolve, 15));
};

class GetterOnlyClient {
	constructor() {
		this.tracked = [];
	}
	get pluginVersionString() {
		return "1ds-getter-only";
	}
	track(Item) {
		this.tracked.push(Item);
	}
	unload(_IsAsync, Complete) {
		Complete({});
	}
}

class SetterClient {
	constructor() {
		this.tracked = [];
		this.setValues = [];
		this.Version = undefined;
	}
	get pluginVersionString() {
		return this.Version;
	}
	set pluginVersionString(Value) {
		this.setValues.push(Value);
		this.Version = Value;
	}
	track(Item) {
		this.tracked.push(Item);
	}
}

class ThrowingSetterClient {
	constructor() {
		this.tracked = [];
	}
	get pluginVersionString() {
		return "refuses-set";
	}
	set pluginVersionString(_Value) {
		throw new Error("setter refused");
	}
	track(Item) {
		this.tracked.push(Item);
	}
}

class ThrowingTrackClient {
	constructor() {
		this.Version = undefined;
	}
	get pluginVersionString() {
		return this.Version;
	}
	set pluginVersionString(Value) {
		this.Version = Value;
	}
	track(_Item) {
		throw new Error("track exploded");
	}
}

const Unhandled = [];
const OnUnhandled = (Reason) => {
	Unhandled.push(Reason);
};
process.on("unhandledRejection", OnUnhandled);

const OriginalConsoleError = console.error;

async function Main() {
	try {
		const Probe = new GetterOnlyClient();
		const Descriptor = Object.getOwnPropertyDescriptor(
			GetterOnlyClient.prototype,
			"pluginVersionString",
		);
		Check(
			"getter-only fake exposes a getter and no setter",
			typeof Descriptor?.get === "function" &&
				typeof Descriptor?.set === "undefined",
		);
		let DirectThrew = false;
		try {
			Probe.pluginVersionString = "direct";
		} catch {
			DirectThrew = true;
		}
		Check(
			"strict direct assignment to the getter-only fake throws",
			DirectThrew,
		);

		if (Compiled && Patched && Patched !== Compiled) {
			const Errors = [];
			const Appender = LoadAppender(Compiled, {
				onUnexpectedError: (Error) => Errors.push(Error),
			});
			const Client = new GetterOnlyClient();
			const Instance = new Appender(
				false,
				"test",
				null,
				"instrumentation-key",
			);
			Instance._asyncAiCore = Promise.resolve(Client);
			Unhandled.length = 0;
			Instance.log("event", { properties: { version: "1.2.3" } });
			await Tick();
			Check(
				"negative control: unpatched async callback rejects unhandled",
				Unhandled.length === 1 &&
					String(Unhandled[0]).includes("pluginVersionString"),
				`unhandled=${Unhandled.length}`,
			);
			Check(
				"negative control: track is never reached",
				Client.tracked.length === 0,
			);
			Unhandled.length = 0;
		}

		if (Compiled && Patched) {
			let Errors = [];
			let Reported = [];
			const Loaded = LoadAppender(Patched, {
				onUnexpectedError: (Error) => Reported.push(Error),
			});
			console.error = (...Arguments) => {
				Errors.push(Arguments);
			};

			// Getter-only client, async path: no throw, no unhandled rejection, track still runs.
			{
				const Client = new GetterOnlyClient();
				const Instance = new Loaded(
					false,
					"test",
					null,
					"instrumentation-key",
				);
				Instance._asyncAiCore = Promise.resolve(Client);
				Unhandled.length = 0;
				Errors = [];
				Reported = [];
				Instance.log("event", { properties: { version: "1.2.3" } });
				await Tick();
				Check(
					"getter-only async: no unhandledRejection",
					Unhandled.length === 0,
					`unhandled=${Unhandled.length}`,
				);
				Check(
					"getter-only async: no unexpected error reported",
					Reported.length === 0 && Errors.length === 0,
				);
				Check(
					"getter-only async: telemetry is still tracked",
					Client.tracked.length === 1 &&
						Client.tracked[0].name === "test/event" &&
						Client.tracked[0].baseData.properties.version ===
							"1.2.3",
				);
				Check(
					"getter-only async: getter value stays intact",
					Client.pluginVersionString === "1ds-getter-only",
				);
			}

			// Getter-only client, sync path: guard catches nothing and track still runs.
			{
				const Client = new GetterOnlyClient();
				const Instance = new Loaded(false, "test", null, () => Client);
				Unhandled.length = 0;
				Errors = [];
				Reported = [];
				Instance.log("event", { properties: { version: "1.2.3" } });
				await Tick();
				Check(
					"getter-only sync: no unhandledRejection",
					Unhandled.length === 0,
				);
				Check(
					"getter-only sync: telemetry is still tracked",
					Client.tracked.length === 1 &&
						Client.tracked[0].name === "test/event",
				);
			}

			// Setter client, async path: version still reaches the setter and track runs.
			{
				const Client = new SetterClient();
				const Instance = new Loaded(
					false,
					"test",
					null,
					"instrumentation-key",
				);
				Instance._asyncAiCore = Promise.resolve(Client);
				Unhandled.length = 0;
				Errors = [];
				Reported = [];
				Instance.log("event", { properties: { version: "4.5.6" } });
				await Tick();
				Check(
					"setter async: version is assigned through the setter",
					Client.setValues.length === 1 &&
						Client.setValues[0] === "4.5.6" &&
						Client.Version === "4.5.6",
				);
				Check(
					"setter async: telemetry is tracked",
					Client.tracked.length === 1 &&
						Client.tracked[0].name === "test/event",
				);
				Check(
					"setter async: no errors",
					Unhandled.length === 0 &&
						Reported.length === 0 &&
						Errors.length === 0,
				);
			}

			// Missing version falls back to Unknown through a writable data property.
			{
				const Client = {
					pluginVersionString: "old",
					tracked: [],
					track(Item) {
						this.tracked.push(Item);
					},
				};
				const Instance = new Loaded(false, "test", null, () => Client);
				Instance.log("event", {});
				Check(
					"writable data property: missing version falls back to Unknown",
					Client.pluginVersionString === "Unknown" &&
						Client.tracked.length === 1,
				);
			}

			// Throwing setter is caught; track still runs and nothing is reported.
			{
				const Client = new ThrowingSetterClient();
				const Instance = new Loaded(
					false,
					"test",
					null,
					"instrumentation-key",
				);
				Instance._asyncAiCore = Promise.resolve(Client);
				Unhandled.length = 0;
				Errors = [];
				Reported = [];
				Instance.log("event", { properties: { version: "7.8.9" } });
				await Tick();
				Check(
					"throwing setter: track still runs",
					Client.tracked.length === 1,
				);
				Check(
					"throwing setter: no error escapes",
					Unhandled.length === 0 &&
						Reported.length === 0 &&
						Errors.length === 0,
				);
			}

			// A throwing callback in the async path is reported through the rejection handler.
			{
				const Client = new ThrowingTrackClient();
				const Instance = new Loaded(
					false,
					"test",
					null,
					"instrumentation-key",
				);
				Instance._asyncAiCore = Promise.resolve(Client);
				Unhandled.length = 0;
				Errors = [];
				Reported = [];
				Instance.log("event", { properties: { version: "1.2.3" } });
				await Tick();
				Check(
					"async callback error: no unhandledRejection",
					Unhandled.length === 0,
					`unhandled=${Unhandled.length}`,
				);
				Check(
					"async callback error: reported once via onUnexpectedError",
					Reported.length === 1 &&
						Reported[0].message === "track exploded",
				);
				Check(
					"async callback error: console.error is called once",
					Errors.length === 1,
				);
			}
		}
	} finally {
		console.error = OriginalConsoleError;
		process.off("unhandledRejection", OnUnhandled);
	}
}

await Main();

if (Failures > 0) {
	console.error(`\n${Failures} check(s) failed`);
	process.exit(1);
}
console.log("\nTelemetryAppender selftest passed");
