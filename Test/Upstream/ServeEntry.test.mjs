/**
 * # Rest/Test/Upstream/ServeEntry.test.mjs: authored unit checks for the Node
 * server entry (`Artifact/Server/Serve.ts` -> `serve.js`) and its launchers.
 *
 * Run with `node --test Element/Rest/Test/Upstream/ServeEntry.test.mjs`.
 * Imports the TypeScript source directly (Node >= 23 type stripping); the
 * entry's main guard keeps helper imports side-effect free.
 *
 * The spawn tests copy the entry as `serve.js` beside a stub `out/server-main.js`
 * that starts an HTTP server, then launch it as main through a directory
 * symlink (or Windows junction when symlink creation is not permitted) - the
 * `.notes`/`C:\Users\...` layout where `process.argv[1]` keeps the link
 * spelling while `import.meta.url` is the real path. Set `LAND_SERVE_GENERATED` to run
 * the same main/import checks against a built `serve.js`; when unset the repo
 * `Element/Rest/Target/Microsoft/VSCode/serve.js` is used when present.
 */

import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import {
	copyFileSync,
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmdirSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import net from "node:net";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const RepositoryRoot = path.resolve(
	path.dirname(fileURLToPath(import.meta.url)),
	"../../../..",
);
const SourceDirectory = path.join(
	RepositoryRoot,
	"Element/Rest/Configuration/Source",
);
const EntrySource = path.join(SourceDirectory, "Artifact/Server/Serve.ts");
const GeneratedServe = process.env.LAND_SERVE_GENERATED
	? path.resolve(process.env.LAND_SERVE_GENERATED)
	: path.join(
			RepositoryRoot,
			"Element/Rest/Target/Microsoft/VSCode/serve.js",
		);
const Entry = await import(pathToFileURL(EntrySource).href);

const Sleep = (Milliseconds) =>
	new Promise((Resolve) => setTimeout(Resolve, Milliseconds));

const FreePort = () =>
	new Promise((Resolve, Reject) => {
		const Server = net.createServer();
		Server.once("error", Reject);
		Server.listen(0, "127.0.0.1", () => {
			const Address = Server.address();
			const Port =
				typeof Address === "object" && Address ? Address.port : 0;
			Server.close(() => Resolve(Port));
		});
	});

// Stub upstream server entry: records the argv the authored serve.js handed to
// it, then listens on --port and answers 200 for GET /. It never starts the
// extension host, so the test is fast and needs no product tree.
const StubServerMain = [
	'import http from "node:http";',
	'import { writeFileSync } from "node:fs";',
	"const Arguments = process.argv.slice(2);",
	'const Port = Number(Arguments[Arguments.indexOf("--port") + 1]);',
	'writeFileSync(new URL("./server-main.loaded.json", import.meta.url), JSON.stringify({ argv: Arguments, dirname: import.meta.dirname }));',
	"const Server = http.createServer((Request, Response) => {",
	'	Response.writeHead(200, { "content-type": "text/plain" });',
	'	Response.end("ok");',
	"});",
	'Server.listen(Port, "127.0.0.1");',
	"",
].join("\n");

const ImportProbe = [
	'const Entry = await import("./serve.js");',
	"console.log(JSON.stringify({ helper: typeof Entry.Resolve_Server_Arguments, main: typeof Entry.Is_Main }));",
	"",
].join("\n");

function CreateFixture(ServeFile) {
	const Real = mkdtempSync(path.join(os.tmpdir(), "land-serve-main-"));

	mkdirSync(path.join(Real, "out"), { recursive: true });

	copyFileSync(ServeFile, path.join(Real, "serve.js"));

	writeFileSync(path.join(Real, "out", "server-main.js"), StubServerMain);

	writeFileSync(path.join(Real, "import-probe.mjs"), ImportProbe);

	return Real;
}

function CreateAlias(Real) {
	const Alias = path.join(
		os.tmpdir(),
		`land-serve-alias-${process.pid}-${Date.now()}-${Math.random().toString(16).slice(2)}`,
	);

	// Prefer a real directory symlink (the `C:\Users\...` -> `D:\...` shape);
	// fall back to a Windows junction when symlink creation is not permitted.
	for (const Type of process.platform === "win32"
		? ["dir", "junction"]
		: ["dir"]) {
		try {
			symlinkSync(Real, Alias, Type);
			return Alias;
		} catch {
			/* try the next link type */
		}
	}

	return null;
}

function RemoveAlias(Alias) {
	if (!Alias) return;
	try {
		rmdirSync(Alias);
	} catch {
		/* best effort: junction already gone */
	}
}

function Stop(Child) {
	if (!Child || Child.exitCode !== null) return;
	if (process.platform === "win32") {
		spawnSync("taskkill", ["/PID", String(Child.pid), "/T", "/F"], {
			stdio: "ignore",
			timeout: 10_000,
			windowsHide: true,
		});
	} else {
		try {
			Child.kill("SIGKILL");
		} catch {
			/* already gone */
		}
	}
}

async function WaitForHealth(Child, Port, Output) {
	const Deadline = Date.now() + 15_000;
	while (Date.now() < Deadline) {
		if (Child.exitCode !== null) {
			throw new Error(
				`serve.js exited ${Child.exitCode} before listening; output=${Output.Text}`,
			);
		}
		try {
			const Response = await fetch(`http://127.0.0.1:${Port}/`, {
				signal: AbortSignal.timeout(1000),
			});
			await Response.arrayBuffer().catch(() => {});
			if (Response.status === 200) return;
		} catch {
			/* not listening yet */
		}
		await Sleep(100);
	}
	throw new Error(
		`serve.js did not answer health on port ${Port} within 15s; output=${Output.Text}`,
	);
}

async function AssertServeMainListens(ServeFile) {
	const Real = CreateFixture(ServeFile);
	const Alias = CreateAlias(Real);
	const LaunchRoot = Alias ?? Real;
	const Port = await FreePort();
	const Output = { Text: "" };
	const Child = spawn(
		process.execPath,
		[
			path.join(LaunchRoot, "serve.js"),
			"--start-server",
			"--host",
			"127.0.0.1",
			"--port",
			String(Port),
			"--without-connection-token",
			"--accept-server-license-terms",
		],
		{
			cwd: LaunchRoot,
			env: { ...process.env, Smoke: "1", VSCODE_SMOKE_TEST_DRIVER: "" },
			stdio: ["ignore", "pipe", "pipe"],
			windowsHide: true,
		},
	);
	Child.stdout.on("data", (Chunk) => {
		Output.Text += Chunk.toString();
	});
	Child.stderr.on("data", (Chunk) => {
		Output.Text += Chunk.toString();
	});
	try {
		await WaitForHealth(Child, Port, Output);
		assert.equal(
			Child.exitCode,
			null,
			"serve.js stays alive after listening",
		);
		const Marker = path.join(Real, "out", "server-main.loaded.json");
		assert.ok(
			existsSync(Marker),
			"out/server-main.js was loaded by serve.js as main",
		);
		const Loaded = JSON.parse(readFileSync(Marker, "utf8"));
		assert.ok(
			Loaded.argv.includes("--enable-smoke-test-driver"),
			`Smoke=1 reached out/server-main.js: ${JSON.stringify(Loaded.argv)}`,
		);
		assert.equal(
			Loaded.argv[Loaded.argv.indexOf("--port") + 1],
			String(Port),
			"original --port argument passed through",
		);
		assert.ok(
			Loaded.argv.includes("--without-connection-token"),
			"original --without-connection-token argument passed through",
		);
		assert.equal(
			Loaded.dirname,
			path.join(Real, "out"),
			"server-main loaded from the real out directory",
		);
		return { Alias: Boolean(Alias), Port };
	} finally {
		Stop(Child);
		RemoveAlias(Alias);
		rmSync(Real, { force: true, recursive: true });
	}
}

function AssertHelperImportDoesNotStart(ServeFile) {
	const Real = CreateFixture(ServeFile);
	const Alias = CreateAlias(Real);
	try {
		const Result = spawnSync(process.execPath, ["import-probe.mjs"], {
			cwd: Alias ?? Real,
			encoding: "utf8",
			env: { ...process.env, Smoke: "1" },
			timeout: 15_000,
			windowsHide: true,
		});
		assert.equal(
			Result.status,
			0,
			`helper import exits cleanly: ${Result.stderr}`,
		);
		assert.match(
			Result.stdout,
			/"helper":"function"/,
			"importing serve.js exposes the helper functions",
		);
		assert.match(
			Result.stdout,
			/"main":"function"/,
			"importing serve.js exposes Is_Main",
		);
		assert.equal(
			existsSync(path.join(Real, "out", "server-main.loaded.json")),
			false,
			"importing serve.js as a helper must not load out/server-main.js",
		);
	} finally {
		RemoveAlias(Alias);
		rmSync(Real, { force: true, recursive: true });
	}
}

test("smoke-test-driver environment tokens are permissive truthy values only", () => {
	for (const Truthy of [
		"1",
		"true",
		"TRUE",
		"on",
		"ON",
		"yes",
		" Yes ",
		"True",
	]) {
		assert.equal(
			Entry.Is_Smoke_Test_Driver_Enabled(Truthy),
			true,
			`${JSON.stringify(Truthy)} is truthy`,
		);
	}
	for (const Falsy of [
		"",
		"0",
		"false",
		"off",
		"no",
		"enabled",
		"smoke",
		undefined,
		null,
		1,
		true,
	]) {
		assert.equal(
			Entry.Is_Smoke_Test_Driver_Enabled(Falsy),
			false,
			`${JSON.stringify(Falsy)} is not truthy`,
		);
	}
});

test("Smoke or VSCODE_SMOKE_TEST_DRIVER appends --enable-smoke-test-driver once", () => {
	const Base = ["--start-server", "--host", "127.0.0.1", "--port", "8129"];
	assert.deepEqual(
		Entry.Resolve_Server_Arguments(Base, {}),
		Base,
		"default environment leaves arguments untouched",
	);
	assert.deepEqual(
		Entry.Resolve_Server_Arguments(Base, { Smoke: "0" }),
		Base,
		"falsy Smoke leaves arguments untouched",
	);
	assert.deepEqual(
		Entry.Resolve_Server_Arguments(Base, { Smoke: "1" }),
		[...Base, "--enable-smoke-test-driver"],
		"Smoke=1 appends the upstream flag after the fixed arguments",
	);
	assert.deepEqual(
		Entry.Resolve_Server_Arguments(Base, {
			VSCODE_SMOKE_TEST_DRIVER: "true",
		}),
		[...Base, "--enable-smoke-test-driver"],
		"the Land alias appends the upstream flag",
	);
	assert.deepEqual(
		Entry.Resolve_Server_Arguments(
			[...Base, "--enable-smoke-test-driver"],
			{ Smoke: "yes", VSCODE_SMOKE_TEST_DRIVER: "on" },
		),
		[...Base, "--enable-smoke-test-driver"],
		"an already-present flag is never duplicated",
	);
	assert.deepEqual(
		Entry.Resolve_Server_Arguments(Base, undefined),
		Base,
		"absent environment object is tolerated",
	);
});

test("upstream playwrightBrowser.ts server arguments pass through unchanged", () => {
	const Playwright = [
		"--disable-telemetry",
		"--disable-experiments",
		"--disable-workspace-trust",
		"--force-disable-user-env",
		"--port=9000",
		"--enable-smoke-test-driver",
		"--accept-server-license-terms",
		"--logsPath=C:\\Temp\\logs\\server",
		"--server-data-dir=C:\\Temp\\agent",
		"--extensions-dir=C:\\Temp\\extensions",
		"--log=trace",
		"--extensionDevelopmentPath=C:\\Temp\\ext",
	];
	assert.deepEqual(
		Entry.Resolve_Server_Arguments(Playwright, { Smoke: "1" }),
		Playwright,
		"already-enabled launch is identical",
	);
	assert.deepEqual(
		Entry.Resolve_Server_Arguments(Playwright, {}),
		Playwright,
		"no-env launch is identical",
	);

	const WithoutFlag = Playwright.filter(
		(Each) => Each !== "--enable-smoke-test-driver",
	);
	assert.deepEqual(
		Entry.Resolve_Server_Arguments(WithoutFlag, { Smoke: "1" }),
		[...WithoutFlag, "--enable-smoke-test-driver"],
		"the opt-in flag is appended when the caller did not pass it",
	);
});

test("serve.js sets _VSCODE_FILE_ROOT before loading the upstream server entry", () => {
	const Source = readFileSync(EntrySource, "utf8");
	const Root = Source.indexOf(
		'globalThis._VSCODE_FILE_ROOT = import.meta.dirname + "/out"',
	);
	const Import = Source.indexOf('await import("./out/server-main.js")');
	assert.ok(Root >= 0, "the file-root bootstrap is present");
	assert.ok(Import > Root, "the bootstrap precedes the server import");
	assert.match(
		Source,
		/import\.meta\.main/,
		"uses import.meta.main when the runtime provides it",
	);
	assert.match(
		Source,
		/realpathSync/,
		"resolves junctions/symlinks before comparing paths",
	);
	assert.match(
		Source,
		/Environment\?\.Smoke\b/,
		"reads the Smoke environment variable",
	);
	assert.match(
		Source,
		/Environment\?\.VSCODE_SMOKE_TEST_DRIVER\b/,
		"reads the VSCODE_SMOKE_TEST_DRIVER environment variable",
	);
});

test("Is_Main_Module matches a junction spelling against the real module URL", () => {
	const Real = CreateFixture(EntrySource);
	const Alias = CreateAlias(Real);
	try {
		const RealServe = path.join(Real, "serve.js");
		const ModuleURL = pathToFileURL(RealServe).href;
		assert.equal(
			Entry.Is_Main_Module(RealServe, ModuleURL),
			true,
			"real path matches",
		);
		if (Alias) {
			assert.equal(
				Entry.Is_Main_Module(path.join(Alias, "serve.js"), ModuleURL),
				true,
				"junction path matches after realpath",
			);
			assert.equal(
				Entry.Is_Main_Module(
					path.join(Alias, "serve.js"),
					pathToFileURL(path.join(Alias, "serve.js")).href,
				),
				true,
				"both junction paths match",
			);
		}
		assert.equal(
			Entry.Is_Main_Module(
				path.join(Real, "import-probe.mjs"),
				ModuleURL,
			),
			false,
			"another script does not match",
		);
		assert.equal(
			Entry.Is_Main_Module(undefined, ModuleURL),
			false,
			"absent argv[1] does not match",
		);
		assert.equal(
			Entry.Is_Main_Module(RealServe, "not-a-url"),
			false,
			"unparseable module URL does not match",
		);
	} finally {
		RemoveAlias(Alias);
		rmSync(Real, { force: true, recursive: true });
	}
});

test("serve.js runs as main through a junction path and answers health", async () => {
	const Result = await AssertServeMainListens(EntrySource);
	assert.ok(Result.Port > 0);
});

test("importing serve.js as a helper does not start the server", () => {
	AssertHelperImportDoesNotStart(EntrySource);
});

test("generated serve.js runs as main and answers health (rebuild Rest before expecting this)", async (Context) => {
	if (!existsSync(GeneratedServe)) {
		Context.skip(
			`no generated serve.js at ${GeneratedServe}; pass LAND_SERVE_GENERATED=<path> after building Rest`,
		);
		return;
	}
	const GeneratedText = readFileSync(GeneratedServe, "utf8");
	assert.match(
		GeneratedText,
		/import\.meta\.main|realpathSync/,
		`generated serve.js at ${GeneratedServe} is stale (pre-junction-fix exact path comparison): rebuild Rest with \`cargo build -p Rest --bin Rest\` and restage so Artifact/Server/Serve.js is recompiled and placed`,
	);
	await AssertServeMainListens(GeneratedServe);
	AssertHelperImportDoesNotStart(GeneratedServe);
});
