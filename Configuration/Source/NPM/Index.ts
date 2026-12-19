/**
 * The npm entry point for `@codeeditorland/rest`.
 *
 * This is the package's TypeScript source. It is compiled by Rest itself into
 * `Target/NPM/Index.js`, which is what `main` points at, so the published module
 * is produced by the compiler it wraps rather than written by hand.
 */

import { execFileSync } from "node:child_process";

import { existsSync } from "node:fs";

import { dirname, join } from "node:path";

import { fileURLToPath } from "node:url";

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

export default { getVersion, run };
