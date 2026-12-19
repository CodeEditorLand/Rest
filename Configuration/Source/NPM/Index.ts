/**
 * # Element/Rest/Configuration/Source/NPM/Index.ts: the npm entry point for `@codeeditorland/rest`.
 *
 * ## Contract
 *
 * - `run(<Arguments>) -> <Stdout>`: runs the platform binary at `../../bin/Rest[.exe]` beside the compiled module with `<Arguments>` and returns its UTF-8 stdout.
 * - `getVersion() -> <Version>`: returns the first `v?<Major>.<Minor>.<Patch>` match in `run("--version")`, or `"unknown"` when the binary is missing or the pattern does not match.
 * - Refuses to run when the binary is missing: throws `Error("[Rest] Binary not found at: <Path>")` (mechanism: `existsSync` check before `execFileSync`).
 * - MUST pass arguments as an array to `execFileSync`, never through a shell.
 *
 * ## Limits
 *
 * - The package must be laid out with the binary two levels above the compiled module under `bin/`.
 * - `run` throws on a non-zero exit; `getVersion` swallows every failure and reports `"unknown"`.
 *
 * Because: the published module is compiled by Rest itself into `Target/NPM/Index.js`, which `main` points at, so it is produced by the compiler it wraps.
 */

import { execFileSync } from "node:child_process";

import { existsSync } from "node:fs";

import { dirname, join } from "node:path";

import { fileURLToPath } from "node:url";

/** Directory of the compiled module, used to locate the binary. */
const Here = dirname(fileURLToPath(import.meta.url));

/**
 * The platform binary, as it is laid out in an installed package.
 *
 * Compiled output lives in `Target/NPM`, so the package root is two levels up.
 */
function Binary(): string {

	const Name = process.platform === "win32" ? "Rest.exe" : "Rest";

	return join(Here, "..", "..", "bin", Name);
}

/**
 * Execute the Rest compiler with the given arguments.
 *
 * `execFileSync` is used rather than a shell command string: the arguments are
 * passed as an array, so a path containing a space or a quote cannot change what
 * runs.
 */
export function run(...Arguments: string[]): string {

	const Path = Binary();

	if (!existsSync(Path)) {
		throw new Error(
			`[Rest] Binary not found at: ${Path}\n` +
				"[Rest] The platform package is installed as an optional dependency.",
		);
	}

	return execFileSync(Path, Arguments, { encoding: "utf8" });
}

/** The version the binary reports, or `unknown` when it cannot be read. */
export function getVersion(): string {

	try {
		return run("--version").match(/v?\d+\.\d+\.\d+/)?.[0] || "unknown";
	} catch {
		return "unknown";
	}
}

/** The module's public surface. */
export default { getVersion, run };
