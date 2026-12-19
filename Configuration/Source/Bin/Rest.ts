#!/usr/bin/env node
/**
 * # Rest/Configuration/Source/Bin/Rest.ts: CLI wrapper that hands the arguments to the platform `Rest` binary.
 *
 * @module Bin/Rest
 *
 * ## Contract
 *
 * - `Rest` CLI: resolves the binary as `join(Here, "..", "..", "bin", Name)` where `Name` is `Rest.exe` on `win32` and `Rest` elsewhere, then runs it with `process.argv.slice(2)` unchanged via `execFileSync` and `stdio: "inherit"`.
 * - `MUST` pass the child's exit status through: a non-zero exit throws and `process.exit(status ?? 1)` reports it (mechanism: `try/catch` + `process.exit`).
 * - Refuses a missing binary: prints the expected path and the `npm install`/`npm rebuild` hint to stderr and exits `1` (mechanism: `existsSync` guard + `process.exit(1)`).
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

/** Directory of this module; compiled output lives in `Target/Bin`. */
const Here = dirname(fileURLToPath(import.meta.url));

/** Platform binary name: `Rest.exe` on `win32`, `Rest` elsewhere. */
const Name = process.platform === "win32" ? "Rest.exe" : "Rest";

/** Compiled output lives in `Target/Bin`, so the package root is two levels up. */
const Binary = join(Here, "..", "..", "bin", Name);

if (!existsSync(Binary)) {

	console.error(`[Rest] Binary not found at: ${Binary}`);

	console.error("[Rest] Run: npm install or npm rebuild");

	process.exit(1);
}

try {

	execFileSync(Binary, process.argv.slice(2), { stdio: "inherit" });
} catch (Error) {

	process.exit((Error as { status?: number }).status ?? 1);
}
