#!/usr/bin/env node
/**
 * # Element/Rest/Test/Upstream/Run.mjs: Rest-owned entry point for the upstream VS Code test suite
 *
 * Rest owns the upstream VS Code/Microsoft tests: their opt-in build-time
 * compilation and staging (`Element/Rest/Configuration/Source/Test/**`,
 * `Test/Upstream/Build.ps1`), the staged manifest, the audited applicability
 * profile (`Test/Upstream/Applicability/land.json`) and the Electron oracle
 * (`Test/Upstream/ElectronOracle.mjs`). This script is the per-suite runner
 * entry: it supplies Rest's defaults and delegates all execution to the one
 * shared runtime harness in `Script/Test/run.mjs` (Mocha/Node lane, CDP browser
 * lane, Electron lane seam). It contains no runner logic and no manifest of
 * its own, so there is exactly one implementation of the lanes.
 *
 * ## Opt-in
 *
 * Nothing invokes this program automatically: no package lifecycle hook, no
 * default build and no product script. It only runs when explicitly called
 * (`node Element/Rest/Test/Upstream/Run.mjs ...`, `pnpm Test:Upstream*`, or
 * `pnpm --dir Element/Rest Test:Upstream*`). The staged tree it reads exists
 * only when Rest was compiled with the opt-in `TestStage` Cargo feature and
 * built with `LandTestMode=1` (see `Build.ps1`); with the gate off the shared
 * runner reports the missing manifest and exits non-zero.
 *
 * ## Defaults (overridable by later arguments; `--opt=value` is accepted)
 *
 * - `--out`: `<repo>/Element/Rest/Target/Microsoft/VSCode/out/vs` — Rest's
 *   staged tree (`out/vs/land-test/manifest.json`).
 * - `--applicability-profile`: `Test/Upstream/Applicability/land.json` — the
 *   Rest-owned audited overlay. `--no-applicability` disables it.
 * - `--lane`: the shared runner's default (`node`); pass `--lane browser` or
 *   `--lane electron` to select another shared lane.
 *
 * Every other option (`--variant`, `--module`, `--grep`, `--json`, `--jobs`,
 * `--shard`, `--timeout`, `--reporter`, `--include-tests`, `--node`,
 * `--no-applicability`, `--help`) is forwarded verbatim to `Script/Test/run.mjs`.
 *
 * ## Limits
 *
 * - Does not build or stage anything; run `Build.ps1` first (only when builds
 *   are allowed). Does not launch the app: the browser `tauri` mode needs a
 *   running Mountain DebugREPL (`LAND_TEST_BROWSER_MODE=tauri`,
 *   `LAND_REPL_PORT`), and `--lane electron` stays the shared lane seam.
 * - Exit codes are the shared runner's: 0 ok, 1 test/run failure, 2 usage or
 *   manifest error, 3 lane host adapter not wired.
 */

import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));

// `Element/Rest/Test/Upstream` -> Land root (four levels up).
const REPO_ROOT = path.resolve(HERE, "..", "..", "..", "..");

const SHARED_RUNNER = path.join(REPO_ROOT, "Script", "Test", "run.mjs");

const DEFAULT_OUT = path.join(
	REPO_ROOT,
	"Element",
	"Rest",
	"Target",
	"Microsoft",
	"VSCode",
	"out",
	"vs",
);

const DEFAULT_PROFILE = path.join(HERE, "Applicability", "land.json");

const USAGE = `Usage:
  node Element/Rest/Test/Upstream/Run.mjs [shared-runner options]

Rest-owned defaults (overridden by an explicit option of the same name):
  --out <dir>                     ${DEFAULT_OUT}
  --applicability-profile <path>  ${DEFAULT_PROFILE}

All other options are the shared runtime harness options; see
  node Script/Test/run.mjs --help
or Script/Test/README.md. Exit codes: 0 ok, 1 test/run failure, 2 usage or
manifest error, 3 lane host adapter not wired.`;

const argv = process.argv.slice(2);

if (argv.includes("--help") || argv.includes("-h")) {
	console.log(USAGE);
	console.log("\n--- shared runtime harness ---\n");
}

const hasOption = (name) =>
	argv.some((arg) => arg === name || arg.startsWith(`${name}=`));

const forward = [];

if (!hasOption("--out")) {
	forward.push("--out", DEFAULT_OUT);
}

if (
	!hasOption("--applicability-profile") &&
	!argv.includes("--no-applicability")
) {
	forward.push("--applicability-profile", DEFAULT_PROFILE);
}

forward.push(...argv);

if (!fs.existsSync(SHARED_RUNNER)) {
	console.error(
		`Rest upstream runner: shared runtime harness missing at ${SHARED_RUNNER}`,
	);
	process.exit(2);
}

const child = spawnSync(process.execPath, [SHARED_RUNNER, ...forward], {
	cwd: REPO_ROOT,
	env: process.env,
	stdio: "inherit",
});

if (child.error) {
	console.error(
		`Rest upstream runner: cannot launch shared runtime harness: ${child.error.message}`,
	);
	process.exit(2);
}

if (child.signal) {
	console.error(
		`Rest upstream runner: shared runtime harness terminated by ${child.signal}`,
	);
	process.exit(1);
}

process.exit(child.status ?? 1);
