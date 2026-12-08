#!/usr/bin/env node
/**
 * The `Rest` command, as the package exposes it.
 *
 * A thin wrapper: it locates the platform binary beside itself and hands it the
 * arguments unchanged, passing the child's exit status through so a script that
 * checks `$?` sees the compiler's answer rather than this wrapper's.
 */

import { execFileSync } from "node:child_process";

import { existsSync } from "node:fs";

import { dirname, join } from "node:path";

import { fileURLToPath } from "node:url";

const Here = dirname(fileURLToPath(import.meta.url));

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
