/**
 * # Rest/Configuration/Source/Artifact/Server/Serve.ts: Node server entry placed as `serve.js`.
 *
 * Compiled by `Configuration/Build.rs` `Scripts()` to
 * `OUT_DIR/Artifact/Server/Serve.js` and embedded by
 * `Artifact::Server::Candidate::Fn` as the inline `data:text/javascript,`
 * candidate body. `server-main.js` needs `globalThis._VSCODE_FILE_ROOT`
 * before anything loads: `vs/base/common/network.js` throws
 * `Cannot determine URI for module id!` without it, and `webClientServer.js`
 * computes `APP_ROOT` from that call at module scope.
 *
 * ## Contract
 *
 * - Sets `globalThis._VSCODE_FILE_ROOT` to `<serve.js directory>/out` before
 *   `./out/server-main.js` is imported.
 * - `Is_Smoke_Test_Driver_Enabled(Value) -> boolean`: true for the trimmed,
 *   ASCII case-insensitive values `1`, `true`, `on` and `yes`; false for every
 *   other value (including absent).
 * - `Resolve_Server_Arguments(Arguments, Environment) -> Array<string>`:
 *   returns a copy of `Arguments` with `--enable-smoke-test-driver` appended
 *   when the inherited environment carries a truthy `Smoke` or
 *   `VSCODE_SMOKE_TEST_DRIVER` value and the flag is not already present.
 *   Every other argument, including upstream `playwrightBrowser.ts` flags
 *   (`--port=`, `--logsPath=`, `--server-data-dir=`, `--extensions-dir=`,
 *   `--accept-server-license-terms`, ...), is passed through untouched; the
 *   upstream server entry owns their parsing.
 * - `Is_Main_Module(ScriptPath, ModuleURL) -> boolean`: whether `ScriptPath`
 *   names this module, comparing `realpathSync.native` results so a junction
 *   or symlink spelling of the package (`process.argv[1]` keeps the launcher's
 *   spelling, e.g. a directory junction on another drive) still matches the
 *   resolved `import.meta.url` (the physical `file://` URL). Windows
 *   comparisons fold case.
 * - `Is_Main() -> boolean`: `import.meta.main` when the Node runtime provides
 *   it (Node >= 22.18 / 24.2, including the bundled Node 24.24), otherwise
 *   `Is_Main_Module()`.
 * - When this file is the Node entry, installs the resolved arguments on
 *   `process.argv` and imports `./out/server-main.js`. Importing the module
 *   for its helpers performs no server start.
 *
 * ## Limits
 *
 * - Does not parse or validate server flags and does not implement the HTTP
 *   server, WebSocket upgrade or extension host; upstream `out/server-main.js`
 *   owns all of those.
 * - Does not set `--start-server`: upstream `server-main.js` starts the server
 *   when no CLI subcommand is present, and Mountain passes `--start-server`
 *   explicitly.
 * - Entry detection requires an ESM entry (this file uses top-level await and
 *   exports); the CJS `require.main === module` form cannot apply.
 */

import { realpathSync } from "node:fs";

import { resolve } from "node:path";

import { fileURLToPath } from "node:url";

globalThis._VSCODE_FILE_ROOT = import.meta.dirname + "/out";

/**
 * The inherited process environment for this standalone server entry. The
 * entry is embedded as a data URL with no module graph for the generated
 * Common environment accessors, so this file owns exactly one raw
 * process-environment read and every consumer calls it at use time.
 */
const InheritedEnvironment = () => process.env;

/** Whether one environment value asks for the upstream smoke-test driver. */
export const Is_Smoke_Test_Driver_Enabled = (Value) => {
	if (typeof Value !== "string") return false;

	return ["1", "true", "on", "yes"].includes(Value.trim().toLowerCase());
};

/** Append `--enable-smoke-test-driver` when the inherited environment opts in. */
export const Resolve_Server_Arguments = (
	Arguments = [],

	Environment = InheritedEnvironment(),
) => {
	const Next = Array.isArray(Arguments) ? [...Arguments] : [];

	if (
		(Is_Smoke_Test_Driver_Enabled(Environment?.Smoke) ||
			Is_Smoke_Test_Driver_Enabled(
				Environment?.VSCODE_SMOKE_TEST_DRIVER,
			)) &&
		!Next.includes("--enable-smoke-test-driver")
	) {
		Next.push("--enable-smoke-test-driver");
	}

	return Next;
};

/**
 * Whether `ScriptPath` names this module after resolving junctions/symlinks.
 * `process.argv[1]` keeps the spelling the launcher used; `import.meta.url`
 * is the physical path the ESM loader resolved. Exact string equality between
 * the two fails whenever the package is reached through a junction (for
 * example a launcher directory junction pointing at the physical package
 * directory).
 */
export const Is_Main_Module = (
	ScriptPath = process.argv[1],

	ModuleURL = import.meta.url,
) => {
	if (typeof ScriptPath !== "string" || ScriptPath.length === 0) return false;

	const Realpath = (Path) =>
		typeof realpathSync.native === "function"
			? realpathSync.native(Path)
			: realpathSync(Path);

	try {
		const Script = Realpath(resolve(ScriptPath));

		const Module = Realpath(fileURLToPath(ModuleURL));

		return process.platform === "win32"
			? Script.toLowerCase() === Module.toLowerCase()
			: Script === Module;
	} catch {
		// A path that cannot be resolved is not this module; a main invocation
		// resolves (the module file necessarily exists).
		return false;
	}
};

/** Whether this module is the process entry point. */
export const Is_Main = () => {
	if (typeof import.meta.main === "boolean") return import.meta.main;

	return Is_Main_Module();
};

/** Install the resolved arguments and load the upstream server entry. */
export const Serve = async () => {
	process.argv = [
		process.argv[0],

		process.argv[1],
		...Resolve_Server_Arguments(
			process.argv.slice(2),
			InheritedEnvironment(),
		),
	];

	await import("./out/server-main.js");
};

if (Is_Main()) {
	await Serve();
}

export {};
