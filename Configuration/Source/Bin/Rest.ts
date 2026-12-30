#!/usr/bin/env node
/**
 * # Rest/Configuration/Source/Bin/Rest.ts: CLI wrapper that hands the arguments to the platform `Rest` binary.
 *
 * @module Bin/Rest
 *
 * ## Contract
 *
 * - `Rest` CLI: resolves the binary in order - `REST_BINARY_PATH` when set,
 *   the workspace target builds (`Land/Target/release/Rest[.exe]`,
 *   `Land/Target/debug/Rest[.exe]`), then the published copy at
 *   `Element/Rest/bin/Rest[.exe]` - and runs the first that exists with
 *   `process.argv.slice(2)` unchanged via `execFileSync` and
 *   `stdio: "inherit"`.
 * - `MUST` prefer the workspace target over the published copy so a pnpm-linked
 *   `Rest` on PATH runs the binary the developer just built (mechanism: the two
 *   workspace candidates precede `bin/<Name>`).
 * - `MUST` pass the child's exit status through: a non-zero exit throws and
 *   `process.exit(status ?? 1)` reports it (mechanism: `try/catch` + `process.exit`).
 * - Refuses a missing binary: prints the paths it looked in and the
 *   `cargo build`/`npm install` hint to stderr and exits `1` (mechanism:
 *   `existsSync` guard + `process.exit(1)`).
 *
 * ## Limits
 *
 * - Does not handle signals or spawn errors beyond reading `Error.status`; a missing `status` maps to `1`.
 * - Does not quote or rewrite arguments; `execFileSync` receives the array as-is.
 */

import { execFileSync } from "node:child_process";

import { existsSync } from "node:fs";

import { dirname, join } from "node:path";

import { fileURLToPath } from "node:url";

import { ReadRestBinaryPath } from "@codeeditorland/common/Generated/EnvironmentRegistry/Rest.js";

/** Directory of this module; compiled output lives in `Target/Bin`. */
const Here = dirname(fileURLToPath(import.meta.url));

/** Platform binary name: `Rest.exe` on `win32`, `Rest` elsewhere. */
const Name = process.platform === "win32" ? "Rest.exe" : "Rest";

/**
 * Resolution order: explicit override, the workspace target builds (the shim
 * sits in `Element/Rest/Target/Bin`, so the Land root is four levels up), then
 * the published copy beside the package (`Element/Rest/bin`).
 */
const Candidates = [
	ReadRestBinaryPath(),

	join(Here, "..", "..", "..", "..", "Target", "release", Name),

	join(Here, "..", "..", "..", "..", "Target", "debug", Name),

	join(Here, "..", "..", "bin", Name),
].filter((Each): Each is string => Boolean(Each));

const Binary = Candidates.find((Each) => existsSync(Each));

if (!Binary) {

	console.error(
		`[Rest] Binary not found. Looked in:\n${Candidates.map((Each) => `  ${Each}`).join("\n")}`,
	);

	console.error(
		"[Rest] Run: cargo build -p Rest (workspace) or npm install / npm rebuild (published)",
	);

	process.exit(1);
}

try {

	execFileSync(Binary, process.argv.slice(2), { stdio: "inherit" });
} catch (Error) {

	process.exit((Error as { status?: number }).status ?? 1);
}
