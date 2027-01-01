#!/usr/bin/env node
/**
 * # Element/Rest/Test/Upstream/Automate.mjs: one opt-in automation entry point for the upstream VS Code test stack
 *
 * Runs the existing Rest-owned and shared test programs in a fixed order and
 * aggregates their reports into one machine-readable summary plus a concise
 * Markdown summary. It contains no test assertions and no lane logic: every
 * stage delegates to the existing owner program.
 *
 * ## Stages (explicit opt-in; at least one is required)
 *
 *   --prepare          Stage the upstream test tree through Rest:
 *                      `Target/debug/Rest.exe Server` with cwd `Element/Rest`,
 *                      `LandTestMode=1`, `LandTestRoots=all`. Refuses to run
 *                      unless the binary carries the TestStage feature and no
 *                      other Rest/Maintain process is active.
 *   --node             Shared Mocha Node lane through `Run.mjs --lane node`.
 *   --electron-oracle  Gated Electron oracle through `ElectronOracle.mjs`:
 *                      `check` -> (`install` only with
 *                      `--install-electron-oracle`) -> `stage` -> `check` ->
 *                      `run` -> `diff` against the Land Node-lane report.
 *   --browser          Shared browser lane through `Run.mjs --lane browser`
 *                      (`standalone` headless browser, or `tauri` against a
 *                      running Mountain DebugREPL selected with
 *                      `--browser-mode tauri` / `LAND_TEST_BROWSER_MODE=tauri`).
 *   --server-smoke     `ServerSmoke.mjs --package <app dir>` for a packaged
 *                      Rest Node/Browser server artifact (`node.exe` +
 *                      `serve.js`).
 *   --conformance      Packaged extension conformance scenarios through the
 *                      canonical `Maintain Test --Scenario` owner (default:
 *                      `conformance-extension-roundtrip`,
 *                      `conformance-extension-host-log`; add
 *                      `conformance-extension-suites` for the Rest-staged
 *                      upstream extension-host suites).
 *   --all              All six stages in the order above.
 *
 * Every stage has a wall-clock timeout (defaults per stage; `--timeout <ms>`
 * overrides all). Prerequisites are checked before each stage; an unmet
 * prerequisite makes the stage `blocked` without spawning anything.
 *
 * ## Output
 *
 * `<repo>/Target/tmp/land-test/automation/<UTC timestamp>/` (override with
 * `--report-directory <dir>`) holds:
 *   summary.json   `land.test.automation.v1` machine-readable aggregate
 *   summary.md     concise human-readable summary
 *   reports/       copies of lane reports (node, browser, oracle normalized,
 *                  oracle diff, server smoke, oracle check JSON)
 *   logs/          stdout/stderr logs of every spawned program
 *
 * Exit codes: 0 all requested stages passed (or `--dry-run` plan);
 * 1 a stage failed (Land regression, upstream-baseline candidate or
 * indeterminate); 3 at least one stage blocked and none failed; 2 usage error.
 *
 * ## Failure classification
 *
 *   passed             stage ran green
 *   land-regression    Land-owned defect: staging failed, module failed to
 *                      load or is missing compiled output, server smoke
 *                      failed, or the Electron oracle diff reports
 *                      `land-divergence` (oracle passes, Land fails)
 *   upstream-baseline  Electron oracle diff reports `shared-candidate`,
 *                      `divergent-failure` or `oracle-only` (candidate only:
 *                      both arms consume the same Land-compiled JS; a pristine
 *                      upstream baseline is not run by this program)
 *   blocked            prerequisite unmet or stage timed out; nothing ran
 *   indeterminate      failure without enough evidence to attribute it
 *                      (for example failing Node-lane tests before the oracle
 *                      diff exists, or a runner crash without a report)
 *
 * ## Limits
 *
 * - Never builds Rust, never installs Electron unless
 *   `--install-electron-oracle` is passed, never edits product source, never
 *   spawns Mountain or Tauri itself (`--conformance` delegates packaged
 *   launches to the `Maintain Test --Scenario` owner), and never starts a
 *   competing staging run when another Rest/Maintain process is active.
 * - `--prepare` stages the default Rest tree only; a custom `--out` is
 *   honoured by the run lanes but not by staging.
 * - `--module` filters the Node/browser lanes; the Electron oracle supports
 *   `--grep` only.
 */
import { spawn, spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import net from "node:net";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

import { findBrowser } from "../../../../Script/Test/lib/browser-cdp.mjs";
import { missingHarnessFiles } from "../../../../Script/Test/lib/browser-server.mjs";
import {
	loadManifest,
	moduleFilePath,
} from "../../../../Script/Test/lib/manifest.mjs";
import {
	checkPrerequisites as checkElectronOraclePrerequisites,
	oraclePaths,
} from "./ElectronOracle.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));

/** Land repository root (`Element/Rest/Test/Upstream` -> four levels up). */
export const REPOSITORY_ROOT = path.resolve(HERE, "..", "..", "..", "..");

/** Schema written to `summary.json`. */
export const SUMMARY_SCHEMA = "land.test.automation.v1";

/** Stages in their fixed execution order. */
export const STAGES = Object.freeze([
	"prepare",
	"node",
	"electron-oracle",
	"browser",
	"server-smoke",
	"conformance",
]);

/** Default variant recorded in lane reports. */
export const DEFAULT_VARIANT = "Full";

/** Default scenarios run by the `conformance` stage. */
export const DEFAULT_CONFORMANCE_SCENARIOS = Object.freeze([
	"conformance-extension-roundtrip",
	"conformance-extension-host-log",
]);

/**
 * The scenario ids the conformance stage runs: the explicit
 * `--conformance-scenario` ids, or the default packaged extension scenarios.
 *
 * @param {any} options
 * @returns {string[]}
 */
export function conformanceScenarios(options) {
	return Array.isArray(options.conformanceScenarios) &&
		options.conformanceScenarios.length > 0
		? [...options.conformanceScenarios]
		: [...DEFAULT_CONFORMANCE_SCENARIOS];
}

/** Default compiled `out/vs` tree staged by Rest. */
export const DEFAULT_OUTPUT_DIRECTORY = path.join(
	REPOSITORY_ROOT,
	"Element",
	"Rest",
	"Target",
	"Microsoft",
	"VSCode",
	"out",
	"vs",
);

/** Default wall-clock limits per stage, in milliseconds. */
export const DEFAULT_TIMEOUTS = Object.freeze({
	browser: 1_800_000,
	conformance: 3_600_000,
	"electron-oracle": 1_800_000,
	node: 1_800_000,
	prepare: 1_200_000,
	"server-smoke": 240_000,
});

/** Default DebugREPL loopback port for the browser `tauri` mode. */
export const DEFAULT_REPL_PORT = 5051;

/** Default startup timeout forwarded to ServerSmoke. */
export const DEFAULT_SERVER_STARTUP_TIMEOUT = 60_000;

const RUN_ENTRY = path.join(HERE, "Run.mjs");
const ORACLE_ENTRY = path.join(HERE, "ElectronOracle.mjs");
const SERVER_SMOKE_ENTRY = path.join(HERE, "ServerSmoke.mjs");

// Marker strings embedded in Rest.exe: the TestStage build carries the
// test-build program identity; a default build carries only the refusal text.
const TESTSTAGE_MARKER = "land.test.build.rest";
const STAGE_OPTION_TO_STAGE = new Map([
	["prepare", "prepare"],
	["node", "node"],
	["electronOracle", "electron-oracle"],
	["browser", "browser"],
	["serverSmoke", "server-smoke"],
	["conformance", "conformance"],
]);

const VALUE_OPTIONS = new Map([
	["--variant", "variant"],
	["--out", "output"],
	["--jobs", "jobs"],
	["--grep", "grep"],
	["--module", "module"],
	["--test-timeout", "testTimeout"],
	["--timeout", "timeout"],
	["--package", "packageDirectory"],
	["--server-mode", "serverMode"],
	["--server-startup-timeout", "serverStartupTimeout"],
	["--browser-mode", "browserMode"],
	["--repl-port", "replPort"],
	["--browser-executable", "browserExecutable"],
	["--land-report", "landReport"],
	["--oracle-runlist", "oracleRunlist"],
	["--report-directory", "reportDirectory"],
	["--node-runtime", "nodeRuntime"],
	["--conformance-scenario", "conformanceScenario"],
]);

const BOOLEAN_OPTIONS = new Map([
	["--prepare", "prepare"],
	["--node", "node"],
	["--electron-oracle", "electronOracle"],
	["--browser", "browser"],
	["--server-smoke", "serverSmoke"],
	["--conformance", "conformance"],
	["--all", "all"],
	["--dry-run", "dryRun"],
	["--include-tests", "includeTests"],
	["--install-electron-oracle", "installElectronOracle"],
	["--help", "help"],
	["-h", "help"],
]);

export class UsageError extends Error {
	constructor(message) {
		super(message);
		this.name = "UsageError";
	}
}

export const USAGE = `Usage:
  node Element/Rest/Test/Upstream/Automate.mjs <stage>... [options]

Stages (explicit opt-in; at least one is required; --all selects all six):
  --prepare              Stage upstream tests: Target/debug/Rest.exe Server from
                         Element/Rest with LandTestMode=1 and LandTestRoots=all.
                         Requires a TestStage Rest.exe and no active Rest/Maintain.
  --node                 Mocha Node lane through Element/Rest/Test/Upstream/Run.mjs.
  --electron-oracle      Gated Electron oracle check -> stage -> run -> diff.
  --browser              Browser lane through Run.mjs --lane browser.
  --server-smoke         Packaged server HTTP smoke (requires --package <app dir>).
  --conformance          Packaged extension conformance scenarios through
                         Maintain Test --Scenario (requires --package <app dir>).
  --all                  --prepare --node --electron-oracle --browser --server-smoke --conformance

Options:
  --variant <name>               Variant recorded in reports (default: Full).
  --out <dir>                    Compiled out/vs or its parent out/ (default:
                                 Element/Rest/Target/Microsoft/VSCode/out/vs).
  --jobs <n>                     Node lane shard processes, 1..32 (default: 1).
  --grep <text>                  Mocha title filter forwarded to the lanes.
  --module <id>                  Manifest module filter for node/browser (repeatable).
  --include-tests                Include per-test outcomes in Node/browser reports.
  --node-runtime <path>          Node executable for the Node lane (forwarded as --node).
  --test-timeout <ms>            Mocha test timeout forwarded to the lanes.
  --timeout <ms>                 Wall-clock limit for every spawned stage (overrides defaults).
  --report-directory <dir>       Exact output directory (default: timestamped under
                                 Target/tmp/land-test/automation/).
  --dry-run                      Check prerequisites and print planned commands; run nothing.

Electron oracle:
  --install-electron-oracle      Explicitly run \`ElectronOracle.mjs install\` first
                                 (downloads the pinned Electron dependencies).
  --land-report <path>           Land Node-lane report for \`diff\` (default: this run's
                                 node report, else Target/tmp/land-test/node.report.json).
  --oracle-runlist <path>        Optional bounded runlist for \`ElectronOracle run\`
                                 (one vs/...test.js per line; default: all staged modules).

Browser lane:
  --browser-mode <standalone|tauri>  Default: LAND_TEST_BROWSER_MODE or standalone.
  --repl-port <n>                    DebugREPL port for tauri mode (default: LAND_REPL_PORT or 5051).
  --browser-executable <path>        Headless browser for standalone mode.

Server smoke:
  --package <dir>                Packaged app directory (or package root with app\\) containing
                                 node.exe and serve.js.
  --server-mode <auto|node|browser>  Default: auto.
  --server-startup-timeout <ms>  ServerSmoke startup timeout (default: 60000).

Conformance:
  --conformance-scenario <id>    Scenario id run through Maintain Test --Scenario
                                 (repeatable; default:
                                 conformance-extension-roundtrip,
                                 conformance-extension-host-log).
  --package <dir>                Packaged app directory (shared with server smoke).

  --help, -h                     Show this help.

Environment gates: LandTestMode/LandTestRoots are set only for --prepare;
LAND_ELECTRON_ORACLE=1 is set only for --electron-oracle children;
LAND_TEST_BROWSER_MODE/LAND_REPL_PORT/LAND_TEST_BROWSER are forwarded to --browser.

Exit codes: 0 passed or dry-run plan; 1 failed; 3 blocked; 2 usage error.`;

// ---------------------------------------------------------------------------
// Small utilities
// ---------------------------------------------------------------------------

/**
 * @param {unknown} error
 * @returns {string}
 */
function describeError(error) {
	if (error instanceof Error) {
		return error.message;
	}
	return String(error);
}

/**
 * @param {string} text
 * @param {number} limit
 * @returns {string}
 */
function tail(text, limit = 4000) {
	const value = String(text ?? "");
	return value.length > limit ? value.slice(-limit) : value;
}

/**
 * Quote one command argument for display only (the program is spawned without
 * a shell; this string is for humans and reports).
 *
 * @param {string} argument
 * @returns {string}
 */
export function quoteArgument(argument) {
	const value = String(argument);
	if (value.length === 0) {
		return '""';
	}
	if (/[\s"]/u.test(value)) {
		return `"${value.replace(/"/g, '\\"')}"`;
	}
	return value;
}

/**
 * @param {string} executable
 * @param {string[]} commandArguments
 * @returns {string}
 */
export function formatCommand(executable, commandArguments) {
	return [executable, ...commandArguments].map(quoteArgument).join(" ");
}

/**
 * @param {unknown} value
 * @param {string} option
 * @param {number} minimum
 * @param {number} maximum
 * @returns {number}
 */
function parseInteger(value, option, minimum, maximum) {
	const text = String(value).trim();
	const number = Number(text);
	if (
		text.length === 0 ||
		!Number.isFinite(number) ||
		!Number.isInteger(number) ||
		number < minimum ||
		number > maximum
	) {
		throw new UsageError(
			`${option} must be an integer between ${minimum} and ${maximum} (got ${JSON.stringify(value)})`,
		);
	}
	return number;
}

/**
 * @param {string} filePath
 * @returns {{ exists: boolean, value: any, error: string | null }}
 */
export function readJSONFile(filePath) {
	if (!fs.existsSync(filePath)) {
		return { error: null, exists: false, value: null };
	}
	try {
		return {
			error: null,
			exists: true,
			value: JSON.parse(fs.readFileSync(filePath, "utf8")),
		};
	} catch (error) {
		return { error: describeError(error), exists: true, value: null };
	}
}

/**
 * @param {string} filePath
 * @param {unknown} value
 */
function writeJSONFile(filePath, value) {
	fs.mkdirSync(path.dirname(filePath), { recursive: true });
	fs.writeFileSync(filePath, `${JSON.stringify(value, null, 2)}\n`, "utf8");
}

/**
 * Snapshot a file's existence, size, mtime and SHA-256 so a later step can
 * prove a report was freshly written rather than left over from a prior run.
 *
 * @param {string} filePath
 * @returns {{ exists: boolean, mtimeMilliseconds: number | null, sha256: string | null, sizeBytes: number | null }}
 */
export function snapshotFile(filePath) {
	if (!fs.existsSync(filePath)) {
		return {
			exists: false,
			mtimeMilliseconds: null,
			sha256: null,
			sizeBytes: null,
		};
	}
	const stats = fs.statSync(filePath);
	return {
		exists: true,
		mtimeMilliseconds: stats.mtimeMs,
		sha256: crypto
			.createHash("sha256")
			.update(fs.readFileSync(filePath))
			.digest("hex"),
		sizeBytes: stats.size,
	};
}

/**
 * @param {ReturnType<typeof snapshotFile>} before
 * @param {ReturnType<typeof snapshotFile>} after
 * @returns {boolean}
 */
export function isFreshFile(before, after) {
	if (!after.exists) {
		return false;
	}
	if (!before.exists) {
		return true;
	}
	return (
		after.sha256 !== before.sha256 ||
		after.mtimeMilliseconds > before.mtimeMilliseconds ||
		after.sizeBytes !== before.sizeBytes
	);
}

// ---------------------------------------------------------------------------
// Argument parsing and path resolution
// ---------------------------------------------------------------------------

/**
 * @param {string[]} argv
 */
export function parseArguments(argv) {
	/** @type {Record<string, any>} */
	const options = {
		browserExecutable: undefined,
		browserMode: undefined,
		conformanceScenarios: [],
		dryRun: false,
		grep: undefined,
		help: false,
		includeTests: false,
		installElectronOracle: false,
		jobs: 1,
		landReport: undefined,
		modules: [],
		nodeRuntime: undefined,
		oracleRunlist: undefined,
		output: undefined,
		packageDirectory: undefined,
		replPort: undefined,
		reportDirectory: undefined,
		serverMode: "auto",
		serverStartupTimeout: DEFAULT_SERVER_STARTUP_TIMEOUT,
		stages: [],
		testTimeout: undefined,
		timeout: undefined,
		variant: DEFAULT_VARIANT,
	};

	const selectedStages = new Set();

	for (let index = 0; index < argv.length; index++) {
		const token = argv[index];
		if (token === "--") {
			throw new UsageError(
				"positional arguments are not supported; use the stage flags",
			);
		}
		let name = token;
		let inline;
		if (token.startsWith("--")) {
			const equals = token.indexOf("=");
			if (equals > 0) {
				name = token.slice(0, equals);
				inline = token.slice(equals + 1);
			}
		}

		if (BOOLEAN_OPTIONS.has(name)) {
			if (inline !== undefined) {
				throw new UsageError(`option ${name} does not take a value`);
			}
			const key = BOOLEAN_OPTIONS.get(name);
			if (key === "help") {
				options.help = true;
			} else if (key === "all") {
				for (const stage of STAGES) {
					selectedStages.add(stage);
				}
			} else if (STAGE_OPTION_TO_STAGE.has(key)) {
				selectedStages.add(STAGE_OPTION_TO_STAGE.get(key));
			} else {
				options[key] = true;
			}
			continue;
		}

		const key = VALUE_OPTIONS.get(name);
		if (!key) {
			throw new UsageError(`unknown option ${name}`);
		}
		let value = inline;
		if (value === undefined) {
			if (index + 1 >= argv.length) {
				throw new UsageError(`option ${name} requires a value`);
			}
			value = argv[++index];
		}
		if (key === "module") {
			if (String(value).trim().length === 0) {
				throw new UsageError("--module requires a non-empty module id");
			}
			options.modules.push(String(value).trim());
		} else if (key === "conformanceScenario") {
			const scenario = String(value).trim();
			if (scenario.length === 0) {
				throw new UsageError(
					"--conformance-scenario requires a non-empty scenario id",
				);
			}
			options.conformanceScenarios.push(scenario);
		} else {
			options[key] = value;
		}
	}

	if (options.help) {
		return options;
	}

	options.stages = STAGES.filter((stage) => selectedStages.has(stage));
	if (options.stages.length === 0) {
		throw new UsageError(
			"select at least one stage: --prepare, --node, --electron-oracle, --browser, --server-smoke, --conformance or --all",
		);
	}

	options.variant = String(options.variant ?? "").trim();
	if (options.variant.length === 0) {
		throw new UsageError("--variant requires a non-empty name");
	}
	options.jobs = parseInteger(options.jobs, "--jobs", 1, 32);

	if (options.timeout !== undefined) {
		options.timeout = parseInteger(
			options.timeout,
			"--timeout",
			1_000,
			86_400_000,
		);
	}
	if (options.testTimeout !== undefined) {
		options.testTimeout = parseInteger(
			options.testTimeout,
			"--test-timeout",
			0,
			86_400_000,
		);
	}

	options.serverMode = String(options.serverMode ?? "")
		.trim()
		.toLowerCase();
	if (!["auto", "node", "browser"].includes(options.serverMode)) {
		throw new UsageError(
			`--server-mode must be auto, node or browser (got ${JSON.stringify(options.serverMode)})`,
		);
	}
	options.serverStartupTimeout = parseInteger(
		options.serverStartupTimeout,
		"--server-startup-timeout",
		1_000,
		86_400_000,
	);

	const environmentBrowserMode = String(
		process.env.LAND_TEST_BROWSER_MODE ?? "",
	)
		.trim()
		.toLowerCase();
	options.browserMode = String(
		options.browserMode ?? (environmentBrowserMode || "standalone"),
	)
		.trim()
		.toLowerCase();
	if (!["standalone", "tauri"].includes(options.browserMode)) {
		throw new UsageError(
			`--browser-mode must be standalone or tauri (got ${JSON.stringify(options.browserMode)})`,
		);
	}
	const rawReplPort = options.replPort ?? process.env.LAND_REPL_PORT;
	if (rawReplPort === undefined || String(rawReplPort).trim() === "") {
		options.replPort = DEFAULT_REPL_PORT;
	} else {
		options.replPort = parseInteger(
			rawReplPort,
			"--repl-port/LAND_REPL_PORT",
			1,
			65_535,
		);
	}

	const nonEmptyValueFlags = new Map([
		["browserExecutable", "--browser-executable"],
		["grep", "--grep"],
		["landReport", "--land-report"],
		["nodeRuntime", "--node-runtime"],
		["oracleRunlist", "--oracle-runlist"],
		["output", "--out"],
		["packageDirectory", "--package"],
		["reportDirectory", "--report-directory"],
	]);
	for (const [key, flag] of nonEmptyValueFlags) {
		if (
			typeof options[key] === "string" &&
			options[key].trim().length === 0
		) {
			throw new UsageError(`${flag} requires a non-empty value`);
		}
	}

	return options;
}

/**
 * Resolve `--out` to the compiled `vs` directory, its parent `out` tree and the
 * manifest path. Mirrors `Script/Test/lib/manifest.mjs::resolveOut` but works
 * when the manifest does not exist yet (so blocked runs still report paths).
 *
 * @param {string | undefined} outputArgument
 * @param {string} [repositoryRoot]
 * @param {string} [cwd]
 */
export function resolveOutputDirectory(
	outputArgument,
	repositoryRoot = REPOSITORY_ROOT,
	cwd = process.cwd(),
) {
	const defaultOutputDirectory = path.join(
		repositoryRoot,
		"Element",
		"Rest",
		"Target",
		"Microsoft",
		"VSCode",
		"out",
		"vs",
	);
	let outputDirectory;
	if (
		typeof outputArgument === "string" &&
		outputArgument.trim().length > 0
	) {
		const absolute = path.resolve(cwd, outputArgument);
		if (
			path.basename(absolute).toLowerCase() === "land-test" &&
			fs.existsSync(path.join(absolute, "manifest.json"))
		) {
			outputDirectory = path.dirname(absolute);
		} else if (
			fs.existsSync(path.join(absolute, "land-test", "manifest.json"))
		) {
			outputDirectory =
				path.basename(absolute).toLowerCase() === "land-test"
					? path.dirname(absolute)
					: absolute;
		} else if (path.basename(absolute).toLowerCase() === "vs") {
			outputDirectory = absolute;
		} else if (
			fs.existsSync(
				path.join(absolute, "vs", "land-test", "manifest.json"),
			)
		) {
			outputDirectory = path.join(absolute, "vs");
		} else if (path.basename(absolute).toLowerCase() === "out") {
			outputDirectory = path.join(absolute, "vs");
		} else {
			outputDirectory = absolute;
		}
	} else {
		outputDirectory = defaultOutputDirectory;
	}
	const outputTree =
		path.basename(outputDirectory).toLowerCase() === "vs"
			? path.dirname(outputDirectory)
			: outputDirectory;
	return {
		defaultOutputDirectory,
		manifestPath: path.join(outputDirectory, "land-test", "manifest.json"),
		outputDirectory,
		outputTree,
	};
}

// ---------------------------------------------------------------------------
// Prerequisite inspection (read-only)
// ---------------------------------------------------------------------------

/**
 * Inspect `Target/debug/Rest.exe`: timestamp, size, SHA-256 and whether the
 * binary carries the opt-in TestStage feature (embedded program identity) or
 * the default-build refusal text.
 *
 * @param {string} [binaryPath]
 */
export function inspectTestStageBinary(
	binaryPath = path.join(REPOSITORY_ROOT, "Target", "debug", "Rest.exe"),
) {
	const result = {
		exists: false,
		hasRefusalMarker: false,
		hasTestStageMarker: false,
		modifiedAt: null,
		path: binaryPath,
		sha256: null,
		sizeBytes: null,
		testStage: false,
	};
	if (!fs.existsSync(binaryPath)) {
		return result;
	}
	const stats = fs.statSync(binaryPath);
	const buffer = fs.readFileSync(binaryPath);
	result.exists = true;
	result.modifiedAt = stats.mtime.toISOString();
	result.sizeBytes = stats.size;
	result.sha256 = crypto.createHash("sha256").update(buffer).digest("hex");
	result.hasTestStageMarker = buffer.includes(
		Buffer.from(TESTSTAGE_MARKER, "utf8"),
	);
	result.hasRefusalMarker = buffer.includes(
		Buffer.from(
			"this Rest binary was built without the TestStage feature",
			"utf8",
		),
	);
	result.testStage = result.hasTestStageMarker
		? true
		: result.hasRefusalMarker
			? false
			: null;
	return result;
}

/**
 * Read and validate the staged manifest without failing when absent.
 *
 * @param {{ outputDirectory: string, manifestPath: string }} output
 */
export function inspectManifest(output) {
	const result = {
		buildPresent: false,
		compiledMissing: [],
		compiledMissingCount: 0,
		compiledPresentCount: 0,
		error: null,
		exists: false,
		generator: null,
		modifiedAt: null,
		moduleCount: 0,
		path: output.manifestPath,
		roots: [],
		schema: null,
		sha256: null,
		sizeBytes: null,
		valid: false,
		warnings: [],
	};
	if (!fs.existsSync(output.manifestPath)) {
		return result;
	}
	result.exists = true;
	try {
		const stats = fs.statSync(output.manifestPath);
		const text = fs.readFileSync(output.manifestPath, "utf8");
		result.modifiedAt = stats.mtime.toISOString();
		result.sizeBytes = stats.size;
		result.sha256 = crypto.createHash("sha256").update(text).digest("hex");
		try {
			const raw = JSON.parse(text);
			result.buildPresent = Boolean(
				raw && typeof raw === "object" && raw.build,
			);
		} catch {
			// loadManifest below reports the parse error.
		}
		const manifest = loadManifest(output.manifestPath);
		result.valid = true;
		result.schema = manifest.schema ?? null;
		result.generator = manifest.generator ?? null;
		result.roots = Array.isArray(manifest.roots) ? manifest.roots : [];
		result.warnings = Array.isArray(manifest.warnings)
			? manifest.warnings
			: [];
		result.moduleCount = manifest.modules.length;
		for (const record of manifest.modules) {
			const file = moduleFilePath(output.outputDirectory, record.module);
			if (file && fs.existsSync(file)) {
				result.compiledPresentCount++;
			} else {
				result.compiledMissingCount++;
				if (result.compiledMissing.length < 10) {
					result.compiledMissing.push(record.module);
				}
			}
		}
	} catch (error) {
		result.error = describeError(error);
	}
	return result;
}

/**
 * Presence of the companion test-runtime/test-build files written beside the
 * staged tree (informational, never a hard blocker).
 *
 * @param {{ outputDirectory: string, outputTree: string }} output
 */
export function inspectTestRuntime(output) {
	return {
		certificatePath: path.join(
			output.outputDirectory,
			"land-test",
			"test-build.certificate.json",
		),
		certificatePresent: fs.existsSync(
			path.join(
				output.outputDirectory,
				"land-test",
				"test-build.certificate.json",
			),
		),
		outTreeRuntimePath: path.join(output.outputTree, "test-runtime.json"),
		outTreeRuntimePresent: fs.existsSync(
			path.join(output.outputTree, "test-runtime.json"),
		),
		stagedRuntimePath: path.join(
			output.outputDirectory,
			"land-test",
			"test-runtime.json",
		),
		stagedRuntimePresent: fs.existsSync(
			path.join(output.outputDirectory, "land-test", "test-runtime.json"),
		),
		targetRuntimePath: path.join(
			path.dirname(output.outputTree),
			"test-runtime.json",
		),
		targetRuntimePresent: fs.existsSync(
			path.join(path.dirname(output.outputTree), "test-runtime.json"),
		),
		testBuildPath: path.join(
			output.outputDirectory,
			"land-test",
			"test-build.json",
		),
		testBuildPresent: fs.existsSync(
			path.join(output.outputDirectory, "land-test", "test-build.json"),
		),
	};
}

/**
 * @param {string} imageName
 * @returns {{ available: boolean, processes: Array<{ imageName: string, processID: number }> }}
 */
function listImageProcesses(imageName) {
	if (process.platform !== "win32") {
		return { available: false, processes: [] };
	}
	const result = spawnSync(
		"tasklist.exe",
		["/FI", `IMAGENAME eq ${imageName}`, "/FO", "CSV", "/NH"],
		{ encoding: "utf8", timeout: 10_000, windowsHide: true },
	);
	if (result.error || result.status !== 0) {
		return { available: false, processes: [] };
	}
	const processes = [];
	for (const line of String(result.stdout ?? "").split(/\r?\n/u)) {
		const match = /^"([^"]+)","(\d+)",/u.exec(line.trim());
		if (match) {
			processes.push({
				imageName: match[1],
				processID: Number(match[2]),
			});
		}
	}
	return { available: true, processes };
}

/**
 * List Rest/Maintain processes (staging safety guard) and compiler processes
 * (informational warning).
 */
export function inspectActiveProcesses() {
	const rest = listImageProcesses("Rest.exe");
	const maintain = listImageProcesses("Maintain.exe");
	return {
		available: rest.available && maintain.available,
		blocking: [...rest.processes, ...maintain.processes],
		compilers: [
			...listImageProcesses("cargo.exe").processes,
			...listImageProcesses("rustc.exe").processes,
		],
	};
}

/**
 * @param {number} port
 * @param {string} [host]
 * @param {number} [timeoutMilliseconds]
 * @returns {Promise<boolean>}
 */
export function checkPort(port, host = "127.0.0.1", timeoutMilliseconds = 700) {
	return new Promise((resolve) => {
		const socket = net.connect({ host, port });
		let settled = false;
		const finish = (open) => {
			if (settled) {
				return;
			}
			settled = true;
			socket.destroy();
			resolve(open);
		};
		socket.setTimeout(timeoutMilliseconds);
		socket.once("connect", () => finish(true));
		socket.once("timeout", () => finish(false));
		socket.once("error", () => finish(false));
	});
}

/**
 * Resolve a packaged Rest server artifact directory containing `node.exe` and
 * `serve.js` (the package root containing `app\` is also accepted).
 *
 * @param {string | undefined} packageArgument
 * @param {string} [cwd]
 */
export function inspectServerPackage(packageArgument, cwd = process.cwd()) {
	if (
		typeof packageArgument !== "string" ||
		packageArgument.trim().length === 0
	) {
		return {
			appDirectory: null,
			build: null,
			missing: ["--package"],
			ok: false,
			packageRoot: null,
			provided: false,
		};
	}
	const absolute = path.resolve(cwd, packageArgument);
	const candidates = [absolute, path.join(absolute, "app")];
	let appDirectory = null;
	for (const candidate of candidates) {
		if (
			fs.existsSync(path.join(candidate, "serve.js")) &&
			fs.existsSync(path.join(candidate, "node.exe"))
		) {
			appDirectory = candidate;
			break;
		}
	}
	if (!appDirectory) {
		const missing = [];
		const hasServe = candidates.some((candidate) =>
			fs.existsSync(path.join(candidate, "serve.js")),
		);
		const hasNode = candidates.some((candidate) =>
			fs.existsSync(path.join(candidate, "node.exe")),
		);
		if (!hasServe) {
			missing.push("serve.js");
		}
		if (!hasNode) {
			missing.push("node.exe");
		}
		return {
			appDirectory: null,
			build: null,
			missing,
			ok: false,
			packageRoot: absolute,
			provided: true,
		};
	}
	const buildPath = path.join(path.dirname(appDirectory), "BUILD.json");
	let build = null;
	if (fs.existsSync(buildPath)) {
		try {
			const raw = JSON.parse(fs.readFileSync(buildPath, "utf8"));
			build = {
				createdAt: raw.createdAt ?? null,
				flavor: raw.flavor ?? null,
				httpEntrypoint: raw.httpEntrypoint ?? null,
				httpEntrypointPresent: raw.httpEntrypointPresent ?? null,
				path: buildPath,
				profile: raw.profile ?? null,
				source: raw.source ?? null,
				variant: raw.variant ?? null,
			};
		} catch (error) {
			build = { error: describeError(error), path: buildPath };
		}
	}
	return {
		appDirectory,
		build,
		missing: [],
		nodeExecutable: path.join(appDirectory, "node.exe"),
		ok: true,
		packageRoot: absolute,
		provided: true,
		serveEntry: path.join(appDirectory, "serve.js"),
	};
}

/**
 * @param {ReturnType<typeof inspectManifest>} manifest
 * @returns {Array<{ code: string, message: string, remedy: string }>}
 */
function collectManifestBlockers(manifest) {
	const blockers = [];
	if (!manifest.exists) {
		blockers.push({
			code: "manifest-missing",
			message: `Staged test manifest not found at ${manifest.path}`,
			remedy: "Stage the test tree with a TestStage Rest.exe (LandTestMode=1, LandTestRoots=all), or rerun this automation with --prepare once the TestStage binary exists",
		});
	} else if (!manifest.valid) {
		blockers.push({
			code: "manifest-invalid",
			message: `Staged test manifest at ${manifest.path} could not be read: ${manifest.error ?? "unknown error"}`,
			remedy: "Restage the test tree with --prepare after inspecting the manifest",
		});
	} else if (manifest.moduleCount === 0) {
		blockers.push({
			code: "manifest-empty",
			message: `Staged test manifest at ${manifest.path} lists zero modules`,
			remedy: "Restage the test tree with --prepare (LandTestRoots=all)",
		});
	}
	return blockers;
}

/**
 * @param {string} code
 * @returns {string}
 */
function remedyForOracleIssue(code) {
	if (code === "oracle-install") {
		return "Run `node Element/Rest/Test/Upstream/Automate.mjs --electron-oracle --install-electron-oracle` (or `LAND_ELECTRON_ORACLE=1 node Element/Rest/Test/Upstream/ElectronOracle.mjs install`)";
	}
	if (code === "land-out") {
		return "Stage the test tree with --prepare (or upstream-test-runner's staging) and verify the manifest plus compiled test modules";
	}
	if (code === "upstream") {
		return "Inspect Dependency/Microsoft/Dependency/Editor git state and pins required by ElectronOracle.mjs";
	}
	return "Inspect `ElectronOracle.mjs check --land-out <out>` output";
}

// ---------------------------------------------------------------------------
// Command execution
// ---------------------------------------------------------------------------

/**
 * @param {{ name: string, executable: string, arguments: string[], workingDirectory: string, environmentOverrides?: Record<string, string> }} input
 */
export function createCommandRecord({
	name,
	executable,
	arguments: commandArguments,
	workingDirectory,
	environmentOverrides = {},
}) {
	return {
		arguments: [...commandArguments],
		displayCommand: formatCommand(executable, commandArguments),
		durationMilliseconds: null,
		environmentOverrides: { ...environmentOverrides },
		error: null,
		executable,
		executed: false,
		exitCode: null,
		finishedAt: null,
		name,
		signal: null,
		startedAt: null,
		status: "planned",
		stderrPath: null,
		stderrTail: null,
		stdoutPath: null,
		stdoutTail: null,
		timedOut: false,
		workingDirectory,
	};
}

/**
 * Spawn one program, stream stdout/stderr to log files, enforce a wall-clock
 * timeout (killing the process tree on Windows) and return the captured text.
 *
 * @param {ReturnType<typeof createCommandRecord>} record
 * @param {{ timeoutMilliseconds?: number, stdoutPath: string, stderrPath: string, captureLimitCharacters?: number }} options
 * @returns {Promise<{ record: any, stdout: string, stderr: string }>}
 */
export function executeCommand(
	record,
	{
		timeoutMilliseconds,
		stdoutPath,
		stderrPath,
		captureLimitCharacters = 16 * 1024 * 1024,
	},
) {
	return new Promise((resolve) => {
		fs.mkdirSync(path.dirname(stdoutPath), { recursive: true });
		fs.mkdirSync(path.dirname(stderrPath), { recursive: true });
		const stdoutStream = fs.createWriteStream(stdoutPath);
		const stderrStream = fs.createWriteStream(stderrPath);
		const startedAt = new Date();
		record.executed = true;
		record.startedAt = startedAt.toISOString();
		record.stdoutPath = stdoutPath;
		record.stderrPath = stderrPath;

		let stdout = "";
		let stderr = "";
		let timedOut = false;
		let exitCode = null;
		let signal = null;
		let childClosed = false;
		let pendingStreams = 2;
		let resolved = false;
		let timer = null;
		/** @type {import("node:child_process").ChildProcess | null} */
		let child = null;

		const complete = () => {
			if (resolved || !childClosed || pendingStreams > 0) {
				return;
			}
			resolved = true;
			if (timer) {
				clearTimeout(timer);
			}
			record.durationMilliseconds = Date.now() - startedAt.getTime();
			record.exitCode = exitCode;
			record.finishedAt = new Date().toISOString();
			record.signal = signal;
			record.status = timedOut
				? "timed-out"
				: exitCode === 0 && !record.error
					? "passed"
					: "failed";
			record.stderrTail = tail(stderr);
			record.stdoutTail = tail(stdout);
			record.timedOut = timedOut;
			resolve({ record, stderr, stdout });
		};

		stdoutStream.once("finish", () => {
			pendingStreams--;
			complete();
		});
		stderrStream.once("finish", () => {
			pendingStreams--;
			complete();
		});

		try {
			child = spawn(record.executable, record.arguments, {
				cwd: record.workingDirectory,
				env: { ...process.env, ...record.environmentOverrides },
				stdio: ["ignore", "pipe", "pipe"],
				windowsHide: true,
			});
		} catch (error) {
			record.error = describeError(error);
			childClosed = true;
			stdoutStream.end();
			stderrStream.end();
			complete();
			return;
		}

		child.stdout.on("data", (chunk) => {
			stdoutStream.write(chunk);
			if (stdout.length < captureLimitCharacters) {
				stdout += chunk.toString("utf8");
			}
		});
		child.stderr.on("data", (chunk) => {
			stderrStream.write(chunk);
			if (stderr.length < captureLimitCharacters) {
				stderr += chunk.toString("utf8");
			}
		});

		child.once("error", (error) => {
			record.error = describeError(error);
			if (!childClosed) {
				childClosed = true;
				stdoutStream.end();
				stderrStream.end();
				complete();
			}
		});

		child.once("close", (code, closeSignal) => {
			exitCode = code;
			signal = closeSignal;
			childClosed = true;
			stdoutStream.end();
			stderrStream.end();
			complete();
		});

		if (
			Number.isFinite(timeoutMilliseconds) &&
			Number.isFinite(Number(timeoutMilliseconds)) &&
			Number(timeoutMilliseconds) > 0
		) {
			timer = setTimeout(() => {
				if (childClosed || resolved) {
					return;
				}
				timedOut = true;
				const processID = child?.pid;
				if (!processID) {
					return;
				}
				if (process.platform === "win32") {
					spawnSync(
						"taskkill.exe",
						["/PID", String(processID), "/T", "/F"],
						{ stdio: "ignore", timeout: 15_000, windowsHide: true },
					);
				} else {
					try {
						child.kill("SIGKILL");
					} catch {
						// Process already exited.
					}
				}
			}, Number(timeoutMilliseconds));
		}
	});
}

// ---------------------------------------------------------------------------
// Report classification
// ---------------------------------------------------------------------------

/**
 * Summarize a `land.test.report.v1` report for embedding in summary.json.
 *
 * @param {any} report
 * @param {string} reportPath
 */
export function summarizeHarnessReport(report, reportPath) {
	if (!report || typeof report !== "object") {
		return null;
	}
	const modules = Array.isArray(report.modules) ? report.modules : [];
	return {
		applicability: report.applicability ?? null,
		errors: Array.isArray(report.errors) ? report.errors : [],
		failingModules: modules
			.filter((module) =>
				["failed", "error", "missing", "empty"].includes(module.state),
			)
			.map((module) => ({
				failed: module.failed ?? 0,
				failureCount: Array.isArray(module.failures)
					? module.failures.length
					: 0,
				failures: (Array.isArray(module.failures)
					? module.failures
					: []
				)
					.slice(0, 5)
					.map((failure) => ({
						message: tail(failure?.message ?? "", 300),
						title: failure?.title ?? null,
						type: failure?.type ?? null,
					})),
				module: module.module,
				passed: module.passed ?? 0,
				pending: module.pending ?? 0,
				state: module.state,
			})),
		lane: report.lane ?? null,
		manifest: report.manifest ?? null,
		nodeVersion: report.nodeVersion ?? null,
		ok: report.ok ?? null,
		path: reportPath,
		schema: report.schema ?? null,
		selection: report.selection ?? null,
		target: report.target ?? null,
		totals: report.totals ?? null,
		variant: report.variant ?? null,
		warnings: Array.isArray(report.warnings) ? report.warnings : [],
	};
}

/**
 * Classify a Node/browser lane outcome from its shared report.
 *
 * @param {any} report
 * @param {number | null} exitCode
 * @returns {{ classification: string, detail: string, failingModules: any[] }}
 */
export function classifyHarnessReport(report, exitCode) {
	if (!report || typeof report !== "object") {
		return {
			classification: "indeterminate",
			detail: `lane exited ${exitCode ?? "without a status"} without a readable land.test.report.v1 report`,
			failingModules: [],
		};
	}
	if (report.ok === true && exitCode === 0) {
		return {
			classification: "passed",
			detail: `passed=${report.totals?.passed ?? 0} failed=${report.totals?.failed ?? 0} pending=${report.totals?.pending ?? 0} modules=${report.totals?.modules ?? 0}`,
			failingModules: [],
		};
	}
	if (exitCode === 3) {
		return {
			classification: "blocked",
			detail: `lane host adapter not wired (exit 3): ${(report.errors ?? []).join("; ")}`,
			failingModules: [],
		};
	}
	const failing = (
		Array.isArray(report.modules) ? report.modules : []
	).filter((module) =>
		["failed", "error", "missing", "empty"].includes(module.state),
	);
	const summary = failing.map(
		(module) =>
			`${module.module}(${module.state}, failed=${module.failed ?? 0})`,
	);
	const loadDefects = failing.filter((module) =>
		["error", "missing"].includes(module.state),
	);
	const testFailures = failing.filter((module) => module.state === "failed");
	const emptyModules = failing.filter((module) => module.state === "empty");
	const errors = Array.isArray(report.errors) ? report.errors : [];

	if (loadDefects.length > 0) {
		return {
			classification: "land-regression",
			detail: `${loadDefects.length} module(s) failed to load or lacked compiled output: ${summary.slice(0, 5).join(", ")}${summary.length > 5 ? ", …" : ""}`,
			failingModules: summary,
		};
	}
	if (testFailures.length > 0) {
		return {
			classification: "indeterminate",
			detail: `${testFailures.length} module(s) have failing tests not classified by the applicability overlay: ${summary.slice(0, 5).join(", ")}${summary.length > 5 ? ", …" : ""}; run --electron-oracle to compare with the oracle diff`,
			failingModules: summary,
		};
	}
	if (emptyModules.length > 0) {
		return {
			classification: "indeterminate",
			detail: `${emptyModules.length} module(s) registered zero tests: ${summary.slice(0, 5).join(", ")}`,
			failingModules: summary,
		};
	}
	if (errors.length > 0) {
		return {
			classification: "indeterminate",
			detail: `lane reported errors: ${errors.slice(0, 3).join("; ")}`,
			failingModules: summary,
		};
	}
	return {
		classification: "indeterminate",
		detail: `lane exited ${exitCode ?? "without a status"} with report ok=${String(report.ok)}`,
		failingModules: summary,
	};
}

/**
 * Classify an Electron oracle diff from its category counts.
 *
 * @param {Record<string, number>} categories
 * @returns {{ classification: string, detail: string }}
 */
export function classifyOracleDiff(categories) {
	const counts = categories ?? {};
	const number = (name) => Number(counts[name] ?? 0);
	const agreePass = number("agree-pass");
	const shared = number("shared-candidate");
	const landDivergence = number("land-divergence");
	const oracleOnly = number("oracle-only");
	const divergentFailure = number("divergent-failure");
	const oracleNotRun = number("oracle-not-run");
	const landNotRun = number("land-not-run");
	const filterOrSupport = number("filter-or-support");
	const coverageMismatch = number("coverage-mismatch");

	if (landDivergence > 0) {
		return {
			classification: "land-regression",
			detail: `oracle diff: land-divergence=${landDivergence} (oracle passes, Land fails); shared-candidate=${shared} divergent-failure=${divergentFailure} oracle-only=${oracleOnly} agree-pass=${agreePass}`,
		};
	}
	if (shared + divergentFailure + oracleOnly > 0) {
		return {
			classification: "upstream-baseline",
			detail: `oracle diff: shared-candidate=${shared} divergent-failure=${divergentFailure} oracle-only=${oracleOnly}; failures are shared with the Electron oracle arm on the same Land-compiled JS (upstream baseline candidate; pristine upstream baseline not run)`,
		};
	}
	if (coverageMismatch + filterOrSupport > 0) {
		return {
			classification: "indeterminate",
			detail: `oracle diff: coverage-mismatch=${coverageMismatch} oracle-not-run=${oracleNotRun} land-not-run=${landNotRun} filter-or-support=${filterOrSupport}; no failing divergence proven`,
		};
	}
	return {
		classification: "passed",
		detail: `oracle diff: agree-pass=${agreePass}${oracleNotRun + landNotRun > 0 ? `; coverage gaps only: oracle-not-run=${oracleNotRun} land-not-run=${landNotRun} (compared subset or host-inapplicable modules)` : ""}`,
	};
}

/**
 * Refine a failing Node stage with the Electron oracle diff produced later in
 * the same run. Land divergence wins; otherwise shared/oracle-only failures are
 * upstream-baseline candidates.
 *
 * @param {any[]} stages
 */
export function applyOracleDiffClassification(stages) {
	const oracleStage = stages.find(
		(stage) => stage.stage === "electron-oracle",
	);
	const nodeStage = stages.find((stage) => stage.stage === "node");
	const categories = oracleStage?.evidence?.oracleDiff?.categories;
	if (!categories || !nodeStage) {
		return;
	}
	if (
		nodeStage.status !== "failed" ||
		!["indeterminate", "upstream-baseline"].includes(
			nodeStage.classification,
		)
	) {
		return;
	}
	const verdict = classifyOracleDiff(categories);
	if (
		verdict.classification === "land-regression" ||
		verdict.classification === "upstream-baseline"
	) {
		nodeStage.classification = verdict.classification;
		nodeStage.detail = `${nodeStage.detail} | refined by Electron oracle diff: ${verdict.detail}`;
		nodeStage.evidence.classificationRefinedBy = "electron-oracle-diff";
	}
}

// ---------------------------------------------------------------------------
// Stage record helpers
// ---------------------------------------------------------------------------

/**
 * @param {string} stage
 */
function createStageRecord(stage) {
	return {
		blockers: [],
		classification: "indeterminate",
		command: null,
		commands: [],
		detail: "",
		durationMilliseconds: null,
		evidence: {},
		exitCode: null,
		finishedAt: null,
		report: null,
		signal: null,
		stage,
		startedAt: new Date().toISOString(),
		status: "running",
		substeps: [],
		timedOut: false,
	};
}

/**
 * @param {any} stage
 */
function finishStageRecord(stage) {
	stage.finishedAt = new Date().toISOString();
	stage.durationMilliseconds =
		Date.parse(stage.finishedAt) - Date.parse(stage.startedAt);
	return stage;
}

/**
 * @param {any} stage
 * @param {any[]} blockers
 * @param {string} plannedDetail
 */
function markStageBlocked(stage, blockers, plannedDetail = "") {
	stage.status = "blocked";
	stage.classification = "blocked";
	stage.blockers = blockers;
	stage.detail = `${blockers.map((blocker) => `${blocker.code}: ${blocker.message}`).join("; ")}${plannedDetail ? ` (${plannedDetail})` : ""}`;
	return finishStageRecord(stage);
}

// ---------------------------------------------------------------------------
// Stages
// ---------------------------------------------------------------------------

/**
 * @param {any} context
 */
async function runPrepareStage(context) {
	const { options, output, logsDirectory, repositoryRoot } = context;
	const stage = createStageRecord("prepare");
	const binaryPath = path.join(repositoryRoot, "Target", "debug", "Rest.exe");
	const binary = inspectTestStageBinary(binaryPath);
	const processes = inspectActiveProcesses();
	stage.evidence.restBinary = binary;
	stage.evidence.activeProcesses = processes;

	const command = createCommandRecord({
		arguments: ["Server"],
		environmentOverrides: { LandTestMode: "1", LandTestRoots: "all" },
		executable: binaryPath,
		name: "prepare",
		workingDirectory: path.join(repositoryRoot, "Element", "Rest"),
	});
	stage.command = command;
	stage.commands.push(command);

	const blockers = [];
	if (!binary.exists) {
		blockers.push({
			code: "rest-binary-missing",
			message: `TestStage Rest binary not found at ${binaryPath}`,
			remedy: "Build it first (owner: teststage-compile-fix/lead): cargo build -p Rest --bin Rest --features TestStage --offline",
		});
	} else if (binary.testStage !== true) {
		blockers.push({
			code:
				binary.testStage === false
					? "rest-binary-without-teststage"
					: "rest-binary-unverified",
			message:
				binary.testStage === false
					? `Rest binary at ${binaryPath} is a default build without the TestStage feature (sha256 ${binary.sha256}, modified ${binary.modifiedAt}); ambient LandTestMode would be refused`
					: `Rest binary at ${binaryPath} carries neither the TestStage program marker nor the default-build refusal marker; cannot verify it is a test build`,
			remedy: "Rebuild Rest with the opt-in feature: cargo build -p Rest --bin Rest --features TestStage --offline",
		});
	}
	if (processes.blocking.length > 0) {
		blockers.push({
			code: "staging-process-active",
			message: `Another Rest/Maintain process is running (${processes.blocking.map((entry) => `${entry.imageName} PID ${entry.processID}`).join(", ")}); refusing to start a competing staging run`,
			remedy: "Wait for the active build/staging to finish (coordinate with upstream-test-runner), then rerun",
		});
	}
	if (
		output.outputDirectory.toLowerCase() !==
		output.defaultOutputDirectory.toLowerCase()
	) {
		stage.evidence.warning = `--out ${output.outputDirectory} differs from the Rest staging tree ${output.defaultOutputDirectory}; --prepare stages the default tree only`;
	}
	if (blockers.length > 0) {
		return markStageBlocked(stage, blockers);
	}
	if (options.dryRun) {
		stage.status = "planned";
		stage.classification = "planned";
		stage.detail =
			"dry-run: TestStage Rest.exe verified and no competing process; staging command not executed";
		return finishStageRecord(stage);
	}

	await executeCommand(command, {
		stderrPath: path.join(logsDirectory, "prepare.stderr.log"),
		stdoutPath: path.join(logsDirectory, "prepare.stdout.log"),
		timeoutMilliseconds: options.timeout ?? DEFAULT_TIMEOUTS.prepare,
	});
	stage.exitCode = command.exitCode;
	stage.signal = command.signal;
	stage.timedOut = command.timedOut;

	const manifest = inspectManifest(output);
	stage.evidence.manifestAfter = manifest;
	stage.evidence.testRuntimeAfter = inspectTestRuntime(output);

	if (command.timedOut) {
		stage.status = "timed-out";
		stage.classification = "blocked";
		stage.blockers = [
			{
				code: "stage-timeout",
				message: `prepare exceeded ${options.timeout ?? DEFAULT_TIMEOUTS.prepare} ms and was terminated`,
				remedy: "Inspect the prepare logs or rerun with a larger --timeout",
			},
		];
		stage.detail = stage.blockers[0].message;
	} else if (command.exitCode !== 0 || command.error) {
		stage.status = "failed";
		stage.classification = "land-regression";
		stage.detail = `Rest.exe Server exited ${command.exitCode ?? "without a status"}${command.error ? `: ${command.error}` : ""}; stderr tail: ${tail(command.stderrTail ?? "", 500)}`;
	} else if (
		!manifest.exists ||
		!manifest.valid ||
		manifest.moduleCount === 0
	) {
		stage.status = "failed";
		stage.classification = "land-regression";
		stage.detail = `Rest.exe Server exited 0 but the staged manifest is missing, invalid or empty at ${output.manifestPath}${manifest.error ? `: ${manifest.error}` : ""}`;
	} else {
		stage.status = "passed";
		stage.classification = "passed";
		stage.detail = `staged ${manifest.moduleCount} module(s); ${manifest.compiledPresentCount} compiled present, ${manifest.compiledMissingCount} missing`;
	}
	return finishStageRecord(stage);
}

/**
 * @param {any} context
 */
async function runNodeStage(context) {
	const { options, output, logsDirectory, reportsDirectory, repositoryRoot } =
		context;
	const stage = createStageRecord("node");
	const manifest = inspectManifest(output);
	stage.evidence.manifest = manifest;
	const blockers = collectManifestBlockers(manifest);
	if (
		blockers.length === 0 &&
		manifest.moduleCount > 0 &&
		manifest.compiledPresentCount === 0
	) {
		blockers.push({
			code: "compiled-modules-missing",
			message: `Manifest lists ${manifest.moduleCount} module(s) but none has a compiled .js under ${output.outputDirectory}`,
			remedy: "Restage the test tree with --prepare; the staging output is incomplete",
		});
	}

	const reportPath = path.join(reportsDirectory, "node.report.json");
	const commandArguments = [
		RUN_ENTRY,
		"--lane",
		"node",
		"--out",
		output.outputDirectory,
		"--variant",
		options.variant,
		"--json",
		reportPath,
		"--reporter",
		"none",
		"--jobs",
		String(options.jobs),
	];
	if (options.grep !== undefined) {
		commandArguments.push("--grep", options.grep);
	}
	for (const moduleID of options.modules) {
		commandArguments.push("--module", moduleID);
	}
	if (options.includeTests) {
		commandArguments.push("--include-tests");
	}
	if (options.testTimeout !== undefined) {
		commandArguments.push("--timeout", String(options.testTimeout));
	}
	if (options.nodeRuntime !== undefined) {
		commandArguments.push("--node", options.nodeRuntime);
	}

	const command = createCommandRecord({
		arguments: commandArguments,
		executable: process.execPath,
		name: "node",
		workingDirectory: repositoryRoot,
	});
	stage.command = command;
	stage.commands.push(command);

	if (blockers.length > 0) {
		return markStageBlocked(stage, blockers);
	}
	if (options.dryRun) {
		stage.status = "planned";
		stage.classification = "planned";
		stage.detail = `dry-run: manifest lists ${manifest.moduleCount} module(s); Node lane command not executed`;
		return finishStageRecord(stage);
	}

	await executeCommand(command, {
		stderrPath: path.join(logsDirectory, "node.stderr.log"),
		stdoutPath: path.join(logsDirectory, "node.stdout.log"),
		timeoutMilliseconds: options.timeout ?? DEFAULT_TIMEOUTS.node,
	});
	stage.exitCode = command.exitCode;
	stage.signal = command.signal;
	stage.timedOut = command.timedOut;

	if (command.timedOut) {
		stage.status = "timed-out";
		stage.classification = "blocked";
		stage.blockers = [
			{
				code: "stage-timeout",
				message: `node lane exceeded ${options.timeout ?? DEFAULT_TIMEOUTS.node} ms and was terminated`,
				remedy: "Inspect the node logs or rerun with a larger --timeout",
			},
		];
		stage.detail = stage.blockers[0].message;
		return finishStageRecord(stage);
	}

	const parsed = readJSONFile(reportPath);
	stage.report = summarizeHarnessReport(parsed.value, reportPath);
	if (parsed.error) {
		stage.evidence.reportReadError = parsed.error;
	}
	const verdict = classifyHarnessReport(parsed.value, command.exitCode);
	stage.classification = verdict.classification;
	stage.detail = verdict.detail;
	stage.evidence.failingModules = verdict.failingModules;
	stage.status =
		verdict.classification === "blocked"
			? "blocked"
			: command.exitCode === 0 && parsed.value?.ok === true
				? "passed"
				: "failed";
	if (stage.status === "blocked" && stage.blockers.length === 0) {
		stage.blockers.push({
			code: "lane-host-adapter",
			message: verdict.detail,
			remedy: "Run the lane directly to inspect host adapter wiring",
		});
	}
	return finishStageRecord(stage);
}

/**
 * @param {any} context
 * @param {any} stage
 * @param {string} name
 * @param {string[]} commandArguments
 * @param {{ timeoutMilliseconds?: number, planOnly?: boolean, environmentOverrides?: Record<string, string> }} [options]
 */
async function runOracleSubstep(
	context,
	stage,
	name,
	commandArguments,
	options = {},
) {
	const command = createCommandRecord({
		arguments: commandArguments,
		environmentOverrides: {
			LAND_ELECTRON_ORACLE: "1",
			...(options.environmentOverrides ?? {}),
		},
		executable: process.execPath,
		name,
		workingDirectory: context.repositoryRoot,
	});
	stage.commands.push(command);
	if (stage.command === null) {
		stage.command = command;
	}
	const substep = {
		classification: "planned",
		command,
		durationMilliseconds: null,
		exitCode: null,
		name,
		signal: null,
		status: "planned",
		stderrPath: null,
		stderrTail: null,
		stdoutPath: null,
		stdoutTail: null,
		timedOut: false,
	};
	stage.substeps.push(substep);
	if (context.options.dryRun || options.planOnly) {
		return { command, stderr: "", stdout: "", substep };
	}
	const stdoutPath = path.join(context.logsDirectory, `${name}.stdout.log`);
	const stderrPath = path.join(context.logsDirectory, `${name}.stderr.log`);
	const result = await executeCommand(command, {
		stderrPath,
		stdoutPath,
		timeoutMilliseconds:
			options.timeoutMilliseconds ??
			context.options.timeout ??
			DEFAULT_TIMEOUTS["electron-oracle"],
	});
	substep.durationMilliseconds = command.durationMilliseconds;
	substep.exitCode = command.exitCode;
	substep.signal = command.signal;
	substep.status = command.timedOut
		? "timed-out"
		: command.exitCode === 0 && !command.error
			? "passed"
			: "failed";
	substep.stderrPath = stderrPath;
	substep.stderrTail = command.stderrTail;
	substep.stdoutPath = stdoutPath;
	substep.stdoutTail = command.stdoutTail;
	substep.timedOut = command.timedOut;
	return { command, stderr: result.stderr, stdout: result.stdout, substep };
}

/**
 * @param {any} context
 */
async function runElectronOracleStage(context) {
	const { options, output, reportsDirectory, repositoryRoot } = context;
	const stage = createStageRecord("electron-oracle");
	const paths = oraclePaths(repositoryRoot);
	const landOut = output.outputTree;
	const manifest = inspectManifest(output);
	stage.evidence.manifest = manifest;
	const blockers = collectManifestBlockers(manifest);
	const timeoutMilliseconds =
		options.timeout ?? DEFAULT_TIMEOUTS["electron-oracle"];
	const normalizedCopy = path.join(
		reportsDirectory,
		"electron-oracle.normalized.json",
	);
	const diffOutputPath = path.join(
		reportsDirectory,
		"electron-oracle.diff.json",
	);
	const runMetaCopy = path.join(reportsDirectory, "electron-oracle.run.json");
	for (const stale of [normalizedCopy, diffOutputPath, runMetaCopy]) {
		if (fs.existsSync(stale)) {
			fs.rmSync(stale, { force: true });
		}
	}

	if (options.dryRun) {
		if (options.installElectronOracle) {
			await runOracleSubstep(context, stage, "electron-oracle-install", [
				ORACLE_ENTRY,
				"install",
			]);
		}
		await runOracleSubstep(context, stage, "electron-oracle-check-before", [
			ORACLE_ENTRY,
			"check",
			"--land-out",
			landOut,
			"--json",
		]);
		await runOracleSubstep(context, stage, "electron-oracle-stage", [
			ORACLE_ENTRY,
			"stage",
			"--land-out",
			landOut,
		]);
		const plannedRunArguments = [ORACLE_ENTRY, "run"];
		if (options.oracleRunlist !== undefined) {
			plannedRunArguments.push(
				"--runlist",
				path.resolve(process.cwd(), options.oracleRunlist),
			);
		}
		await runOracleSubstep(
			context,
			stage,
			"electron-oracle-run",
			plannedRunArguments,
		);
		await runOracleSubstep(context, stage, "electron-oracle-diff", [
			ORACLE_ENTRY,
			"diff",
			"--oracle",
			path.join(reportsDirectory, "electron-oracle.normalized.json"),
			"--land",
			options.landReport ?? "<node report.json>",
			"--manifest",
			output.manifestPath,
			"--out",
			path.join(reportsDirectory, "electron-oracle.diff.json"),
		]);
		if (blockers.length > 0) {
			stage.evidence.plannedBlockers = blockers;
			stage.detail = `dry-run: plan recorded; currently blocked by ${blockers.map((blocker) => blocker.code).join(", ")}`;
		} else {
			stage.detail =
				"dry-run: oracle check/stage/run/diff planned; nothing executed";
		}
		stage.status = "planned";
		stage.classification = "planned";
		return finishStageRecord(stage);
	}

	if (blockers.length > 0) {
		stage.command = createCommandRecord({
			arguments: [ORACLE_ENTRY, "check", "--land-out", landOut, "--json"],
			environmentOverrides: { LAND_ELECTRON_ORACLE: "1" },
			executable: process.execPath,
			name: "electron-oracle-check-before",
			workingDirectory: repositoryRoot,
		});
		stage.commands.push(stage.command);
		return markStageBlocked(stage, blockers);
	}

	if (options.installElectronOracle) {
		const install = await runOracleSubstep(
			context,
			stage,
			"electron-oracle-install",
			[ORACLE_ENTRY, "install"],
			{ timeoutMilliseconds: Math.max(timeoutMilliseconds, 900_000) },
		);
		if (install.substep.timedOut) {
			stage.status = "timed-out";
			stage.classification = "blocked";
			stage.blockers = [
				{
					code: "stage-timeout",
					message: `electron oracle install exceeded ${Math.max(timeoutMilliseconds, 900_000)} ms`,
					remedy: "Inspect electron-oracle-install logs and rerun",
				},
			];
			stage.detail = stage.blockers[0].message;
			return finishStageRecord(stage);
		}
		if (install.substep.exitCode !== 0) {
			stage.status = "blocked";
			stage.classification = "blocked";
			stage.blockers = [
				{
					code: "oracle-install-failed",
					message: `ElectronOracle install exited ${install.substep.exitCode}: ${tail(install.stderr || install.stdout, 500)}`,
					remedy: "Inspect the electron-oracle-install logs; install downloads the pinned Electron dependencies",
				},
			];
			stage.detail = stage.blockers[0].message;
			return finishStageRecord(stage);
		}
	}

	// 1. check (pre-stage): oracle-not-staged / oracle-staged-stale are expected
	// before staging; upstream, oracle-install and land-out issues block.
	const checkBefore = await runOracleSubstep(
		context,
		stage,
		"electron-oracle-check-before",
		[ORACLE_ENTRY, "check", "--land-out", landOut, "--json"],
		{ timeoutMilliseconds },
	);
	if (checkBefore.substep.timedOut) {
		stage.status = "timed-out";
		stage.classification = "blocked";
		stage.blockers = [
			{
				code: "stage-timeout",
				message: `electron oracle check exceeded ${timeoutMilliseconds} ms`,
				remedy: "Inspect electron-oracle-check-before logs and rerun",
			},
		];
		stage.detail = stage.blockers[0].message;
		return finishStageRecord(stage);
	}
	let checkValue = null;
	try {
		checkValue = JSON.parse(checkBefore.stdout);
	} catch {
		checkValue = null;
	}
	if (checkValue) {
		writeJSONFile(
			path.join(reportsDirectory, "electron-oracle.check-before.json"),
			checkValue,
		);
		stage.evidence.oracleCheckBefore = {
			issues: checkValue.issues ?? [],
			ok: checkValue.ok ?? null,
			path: path.join(
				reportsDirectory,
				"electron-oracle.check-before.json",
			),
			warnings: checkValue.warnings ?? [],
		};
	}
	const issues = Array.isArray(checkValue?.issues) ? checkValue.issues : [];
	const expectedPreStageIssues = issues.filter((issue) =>
		["oracle-not-staged", "oracle-staged-stale"].includes(issue.code),
	);
	const blockingIssues = issues.filter(
		(issue) =>
			!["oracle-not-staged", "oracle-staged-stale"].includes(issue.code),
	);
	if (blockingIssues.length > 0) {
		stage.blockers = blockingIssues.map((issue) => ({
			code: `oracle-${issue.code}`,
			message: issue.message,
			remedy: remedyForOracleIssue(issue.code),
		}));
		return markStageBlocked(
			stage,
			stage.blockers,
			`expected pre-stage issue(s): ${expectedPreStageIssues.map((issue) => issue.code).join(", ") || "none"}`,
		);
	}
	if (!checkValue && checkBefore.substep.exitCode !== 0) {
		stage.blockers = [
			{
				code: "oracle-check-failed",
				message: `ElectronOracle check exited ${checkBefore.substep.exitCode} without JSON output: ${tail(checkBefore.stderr || checkBefore.stdout, 500)}`,
				remedy: "Run `LAND_ELECTRON_ORACLE=1 node Element/Rest/Test/Upstream/ElectronOracle.mjs check --land-out <out>` directly",
			},
		];
		return markStageBlocked(stage, stage.blockers);
	}

	// 2. stage the oracle root
	const stageSubstep = await runOracleSubstep(
		context,
		stage,
		"electron-oracle-stage",
		[ORACLE_ENTRY, "stage", "--land-out", landOut],
		{ timeoutMilliseconds },
	);
	if (stageSubstep.substep.timedOut) {
		stage.status = "timed-out";
		stage.classification = "blocked";
		stage.blockers = [
			{
				code: "stage-timeout",
				message: `electron oracle stage exceeded ${timeoutMilliseconds} ms`,
				remedy: "Inspect electron-oracle-stage logs and rerun",
			},
		];
		stage.detail = stage.blockers[0].message;
		return finishStageRecord(stage);
	}
	if (stageSubstep.substep.exitCode !== 0) {
		stage.status = "failed";
		stage.classification = "land-regression";
		stage.detail = `ElectronOracle stage exited ${stageSubstep.substep.exitCode}: ${tail(stageSubstep.stderr || stageSubstep.stdout, 700)}`;
		return finishStageRecord(stage);
	}

	// 3. post-stage check (verification; run will validate again)
	const checkAfter = await runOracleSubstep(
		context,
		stage,
		"electron-oracle-check-after",
		[ORACLE_ENTRY, "check", "--land-out", landOut, "--json"],
		{ timeoutMilliseconds },
	);
	let checkAfterValue = null;
	try {
		checkAfterValue = JSON.parse(checkAfter.stdout);
	} catch {
		checkAfterValue = null;
	}
	if (checkAfterValue) {
		writeJSONFile(
			path.join(reportsDirectory, "electron-oracle.check-after.json"),
			checkAfterValue,
		);
		stage.evidence.oracleCheckAfter = {
			issues: checkAfterValue.issues ?? [],
			ok: checkAfterValue.ok ?? null,
			path: path.join(
				reportsDirectory,
				"electron-oracle.check-after.json",
			),
			warnings: checkAfterValue.warnings ?? [],
		};
	}

	// 4. run the oracle
	const runArguments = [ORACLE_ENTRY, "run"];
	if (options.oracleRunlist !== undefined) {
		runArguments.push(
			"--runlist",
			path.resolve(process.cwd(), options.oracleRunlist),
		);
	}
	if (options.grep !== undefined) {
		runArguments.push("--grep", options.grep);
	}
	if (options.testTimeout !== undefined) {
		runArguments.push("--timeout", String(options.testTimeout));
	}
	const normalizedBefore = snapshotFile(paths.normalizedReportPath);
	const runSubstep = await runOracleSubstep(
		context,
		stage,
		"electron-oracle-run",
		runArguments,
		{ timeoutMilliseconds },
	);
	stage.exitCode = runSubstep.substep.exitCode;
	stage.signal = runSubstep.substep.signal;
	stage.timedOut = runSubstep.substep.timedOut;
	if (runSubstep.substep.timedOut) {
		stage.status = "timed-out";
		stage.classification = "blocked";
		stage.blockers = [
			{
				code: "stage-timeout",
				message: `electron oracle run exceeded ${timeoutMilliseconds} ms and was terminated`,
				remedy: "Inspect the electron-oracle-run logs or rerun with a larger --timeout",
			},
		];
		stage.detail = stage.blockers[0].message;
		return finishStageRecord(stage);
	}

	const normalizedFresh = isFreshFile(
		normalizedBefore,
		snapshotFile(paths.normalizedReportPath),
	);
	stage.evidence.normalizedReportFresh = normalizedFresh;
	if (normalizedFresh) {
		fs.copyFileSync(paths.normalizedReportPath, normalizedCopy);
	}
	if (fs.existsSync(paths.runMetaPath)) {
		fs.copyFileSync(paths.runMetaPath, runMetaCopy);
	}
	const normalized = readJSONFile(normalizedCopy);
	if (
		!normalizedFresh ||
		!fs.existsSync(normalizedCopy) ||
		!normalized.value
	) {
		stage.status = "failed";
		stage.classification = "indeterminate";
		stage.detail = `ElectronOracle run exited ${runSubstep.substep.exitCode} without a fresh normalized report${normalizedBefore.exists && !normalizedFresh ? " (a pre-existing normalized report was stale and ignored)" : ""}${normalized.error ? ` (${normalized.error})` : ""}: ${tail(runSubstep.stderr || runSubstep.stdout, 700)}`;
		return finishStageRecord(stage);
	}
	const normalizedModules = Object.values(normalized.value.modules ?? {});
	stage.report = {
		arm: normalized.value.arm ?? "electron-oracle",
		failed: normalizedModules.reduce(
			(sum, record) => sum + (record.failed ?? 0),
			0,
		),
		moduleCount: normalizedModules.length,
		passed: normalizedModules.reduce(
			(sum, record) => sum + (record.passed ?? 0),
			0,
		),
		path: normalizedCopy,
		schema: normalized.value.schema ?? null,
	};
	stage.evidence.rawOracleReportPath = paths.oracleReportPath;
	stage.evidence.runMetaPath = runMetaCopy;
	stage.evidence.receiptPath = paths.receiptPath;

	// 5. diff against the Land Node-lane report
	let landReportPath = null;
	let landReportSource = null;
	if (typeof options.landReport === "string") {
		landReportPath = path.resolve(process.cwd(), options.landReport);
		landReportSource = "explicit";
	} else {
		const thisRunReport = path.join(reportsDirectory, "node.report.json");
		const previousReport = path.join(
			repositoryRoot,
			"Target",
			"tmp",
			"land-test",
			"node.report.json",
		);
		if (fs.existsSync(thisRunReport)) {
			landReportPath = thisRunReport;
			landReportSource = "this-run-node";
		} else if (fs.existsSync(previousReport)) {
			landReportPath = previousReport;
			landReportSource = "previous-default-node";
		}
	}
	if (!landReportPath || !fs.existsSync(landReportPath)) {
		const planned = await runOracleSubstep(
			context,
			stage,
			"electron-oracle-diff",
			[
				ORACLE_ENTRY,
				"diff",
				"--oracle",
				normalizedCopy,
				"--land",
				landReportPath ?? "<node report.json>",
				"--manifest",
				output.manifestPath,
				"--out",
				diffOutputPath,
			],
			{ planOnly: true },
		);
		planned.substep.status = "blocked";
		planned.substep.classification = "blocked";
		stage.blockers.push({
			code: "land-report-missing",
			message: landReportPath
				? `Land Node-lane report not found at ${landReportPath}`
				: "Electron oracle diff needs a Land Node-lane report; none was produced in this run and no --land-report was given",
			remedy: "Run `node Element/Rest/Test/Upstream/Automate.mjs --node --electron-oracle --variant Full` or pass --land-report <node report.json>",
		});
		stage.status = runSubstep.substep.exitCode === 0 ? "blocked" : "failed";
		stage.classification =
			runSubstep.substep.exitCode === 0 ? "blocked" : "indeterminate";
		stage.detail = `oracle run ${runSubstep.substep.exitCode === 0 ? "passed" : `exited ${runSubstep.substep.exitCode}`}; diff blocked: ${stage.blockers[0].message}`;
		return finishStageRecord(stage);
	}

	const diffSubstep = await runOracleSubstep(
		context,
		stage,
		"electron-oracle-diff",
		[
			ORACLE_ENTRY,
			"diff",
			"--oracle",
			normalizedCopy,
			"--land",
			landReportPath,
			"--manifest",
			output.manifestPath,
			"--out",
			diffOutputPath,
		],
		{ timeoutMilliseconds },
	);
	if (diffSubstep.substep.timedOut) {
		stage.status = "timed-out";
		stage.classification = "blocked";
		stage.blockers = [
			{
				code: "stage-timeout",
				message: `electron oracle diff exceeded ${timeoutMilliseconds} ms`,
				remedy: "Inspect electron-oracle-diff logs and rerun",
			},
		];
		stage.detail = stage.blockers[0].message;
		return finishStageRecord(stage);
	}
	const diff = readJSONFile(diffOutputPath);
	if (diffSubstep.substep.exitCode !== 0 || !diff.value) {
		stage.status = "failed";
		stage.classification = "indeterminate";
		stage.detail = `ElectronOracle diff exited ${diffSubstep.substep.exitCode}${diff.error ? `: ${diff.error}` : ""}: ${tail(diffSubstep.stderr || diffSubstep.stdout, 700)}`;
		return finishStageRecord(stage);
	}
	const categories = diff.value.categories ?? {};
	const diffCases = Array.isArray(diff.value.cases) ? diff.value.cases : [];
	stage.evidence.oracleDiff = {
		caseCount: diffCases.length,
		cases: diffCases.slice(0, 50).map((entry) => ({
			category: entry.category,
			fullTitle: entry.fullTitle,
			module: entry.module,
			reason: entry.reason,
		})),
		casesTruncated: diffCases.length > 50,
		categories,
		landReportModifiedAt: fs.statSync(landReportPath).mtime.toISOString(),
		landReportPath,
		landReportSource,
		normalizedReportPath: normalizedCopy,
		path: diffOutputPath,
	};
	const verdict = classifyOracleDiff(categories);
	stage.classification = verdict.classification;
	stage.status = runSubstep.substep.exitCode === 0 ? "passed" : "failed";
	stage.detail = `oracle run exit ${runSubstep.substep.exitCode}; ${verdict.detail}`;
	return finishStageRecord(stage);
}

/**
 * @param {any} context
 */
async function runBrowserStage(context) {
	const { options, output, logsDirectory, reportsDirectory, repositoryRoot } =
		context;
	const stage = createStageRecord("browser");
	const manifest = inspectManifest(output);
	stage.evidence.manifest = manifest;
	const blockers = collectManifestBlockers(manifest);
	const mode = options.browserMode;
	const replPort = options.replPort;
	stage.evidence.mode = mode;

	if (mode === "tauri") {
		const listening = await checkPort(replPort);
		stage.evidence.debugRepl = { listening, port: replPort };
		if (!listening) {
			blockers.push({
				code: "debug-repl-unreachable",
				message: `No DebugREPL listener on 127.0.0.1:${replPort} (browser mode tauri)`,
				remedy: `Start a Mountain DebugREPL build listening on port ${replPort} (LAND_REPL_PORT), or use --browser-mode standalone`,
			});
		}
	} else {
		const browserExecutable = findBrowser({
			env: process.env,
			explicit: options.browserExecutable ?? null,
		});
		const missingHarness = missingHarnessFiles(output.outputDirectory);
		stage.evidence.standalone = {
			browserExecutable,
			missingHarness,
		};
		if (!browserExecutable) {
			blockers.push({
				code: "browser-executable-missing",
				message:
					"No installed Chromium-family browser found for the standalone browser lane",
				remedy: "Install Microsoft Edge or Google Chrome, or pass --browser-executable <path>",
			});
		}
		if (missingHarness.length > 0) {
			blockers.push({
				code: "browser-harness-missing",
				message: `Browser harness is not staged in ${path.join(output.outputDirectory, "land-test")} (missing: ${missingHarness.join(", ")})`,
				remedy: "Stage the harness through Rest (LandTestMode=1), or run the browser lane directly with --stage-harness",
			});
		}
	}

	const reportPath = path.join(reportsDirectory, "browser.report.json");
	const commandArguments = [
		RUN_ENTRY,
		"--lane",
		"browser",
		"--out",
		output.outputDirectory,
		"--variant",
		options.variant,
		"--json",
		reportPath,
		"--reporter",
		"none",
	];
	if (options.grep !== undefined) {
		commandArguments.push("--grep", options.grep);
	}
	for (const moduleID of options.modules) {
		commandArguments.push("--module", moduleID);
	}
	if (options.includeTests) {
		commandArguments.push("--include-tests");
	}
	if (options.testTimeout !== undefined) {
		commandArguments.push("--timeout", String(options.testTimeout));
	}
	const environmentOverrides = { LAND_TEST_BROWSER_MODE: mode };
	if (mode === "tauri") {
		environmentOverrides.LAND_REPL_PORT = String(replPort);
	}
	if (options.browserExecutable !== undefined) {
		environmentOverrides.LAND_TEST_BROWSER = options.browserExecutable;
	}
	const command = createCommandRecord({
		arguments: commandArguments,
		environmentOverrides,
		executable: process.execPath,
		name: "browser",
		workingDirectory: repositoryRoot,
	});
	stage.command = command;
	stage.commands.push(command);

	if (blockers.length > 0) {
		return markStageBlocked(stage, blockers);
	}
	if (options.dryRun) {
		stage.status = "planned";
		stage.classification = "planned";
		stage.detail = `dry-run: browser mode ${mode} prerequisites present; browser lane command not executed`;
		return finishStageRecord(stage);
	}

	await executeCommand(command, {
		stderrPath: path.join(logsDirectory, "browser.stderr.log"),
		stdoutPath: path.join(logsDirectory, "browser.stdout.log"),
		timeoutMilliseconds: options.timeout ?? DEFAULT_TIMEOUTS.browser,
	});
	stage.exitCode = command.exitCode;
	stage.signal = command.signal;
	stage.timedOut = command.timedOut;

	if (command.timedOut) {
		stage.status = "timed-out";
		stage.classification = "blocked";
		stage.blockers = [
			{
				code: "stage-timeout",
				message: `browser lane exceeded ${options.timeout ?? DEFAULT_TIMEOUTS.browser} ms and was terminated`,
				remedy: "Inspect the browser logs or rerun with a larger --timeout",
			},
		];
		stage.detail = stage.blockers[0].message;
		return finishStageRecord(stage);
	}

	const parsed = readJSONFile(reportPath);
	stage.report = summarizeHarnessReport(parsed.value, reportPath);
	if (parsed.error) {
		stage.evidence.reportReadError = parsed.error;
	}
	const verdict = classifyHarnessReport(parsed.value, command.exitCode);
	stage.classification = verdict.classification;
	stage.detail = verdict.detail;
	stage.evidence.failingModules = verdict.failingModules;
	stage.status =
		verdict.classification === "blocked"
			? "blocked"
			: command.exitCode === 0 && parsed.value?.ok === true
				? "passed"
				: "failed";
	if (stage.status === "blocked" && stage.blockers.length === 0) {
		stage.blockers.push({
			code: "lane-host-adapter",
			message: verdict.detail,
			remedy: "Run the browser lane directly to inspect host adapter wiring",
		});
	}
	return finishStageRecord(stage);
}

/**
 * @param {any} context
 */
async function runServerSmokeStage(context) {
	const { options, logsDirectory, reportsDirectory, repositoryRoot } =
		context;
	const stage = createStageRecord("server-smoke");
	const packageInfo = inspectServerPackage(options.packageDirectory);
	stage.evidence.package = packageInfo;
	const blockers = [];
	if (!packageInfo.ok) {
		blockers.push({
			code: packageInfo.provided
				? "server-package-incomplete"
				: "server-package-missing",
			message: packageInfo.provided
				? `Packaged server app at ${packageInfo.packageRoot} is missing ${packageInfo.missing.join(", ")} (expected node.exe and serve.js)`
				: "No --package <app dir> was given; ServerSmoke needs a packaged Rest Node/Browser server artifact (node.exe + serve.js)",
			remedy: "Package a Rest server profile (debug-server-node or web-browser) and pass --package <app dir containing node.exe and serve.js>",
		});
	}
	const reportPath = path.join(reportsDirectory, "server-smoke.json");
	const command = createCommandRecord({
		arguments: [
			SERVER_SMOKE_ENTRY,
			"--package",
			packageInfo.appDirectory ?? packageInfo.packageRoot ?? "<app dir>",
			"--mode",
			options.serverMode,
			"--json",
			"--timeout",
			String(options.serverStartupTimeout),
		],
		executable: process.execPath,
		name: "server-smoke",
		workingDirectory: repositoryRoot,
	});
	stage.command = command;
	stage.commands.push(command);

	if (blockers.length > 0) {
		return markStageBlocked(stage, blockers);
	}
	if (options.dryRun) {
		stage.status = "planned";
		stage.classification = "planned";
		stage.detail = `dry-run: server package ${packageInfo.appDirectory} resolved; ServerSmoke command not executed`;
		return finishStageRecord(stage);
	}

	const result = await executeCommand(command, {
		stderrPath: path.join(logsDirectory, "server-smoke.stderr.log"),
		stdoutPath: path.join(logsDirectory, "server-smoke.stdout.log"),
		timeoutMilliseconds:
			options.timeout ?? DEFAULT_TIMEOUTS["server-smoke"],
	});
	stage.exitCode = command.exitCode;
	stage.signal = command.signal;
	stage.timedOut = command.timedOut;
	if (command.timedOut) {
		stage.status = "timed-out";
		stage.classification = "blocked";
		stage.blockers = [
			{
				code: "stage-timeout",
				message: `server smoke exceeded ${options.timeout ?? DEFAULT_TIMEOUTS["server-smoke"]} ms and was terminated`,
				remedy: "Inspect the server-smoke logs or rerun with a larger --timeout",
			},
		];
		stage.detail = stage.blockers[0].message;
		return finishStageRecord(stage);
	}
	let smoke = null;
	try {
		smoke = JSON.parse(result.stdout);
	} catch {
		smoke = null;
	}
	if (smoke) {
		writeJSONFile(reportPath, smoke);
		stage.report = {
			failedChecks: (smoke.checks ?? [])
				.filter((check) => check.required && !check.ok)
				.map((check) => ({ detail: check.detail, id: check.id })),
			mode: smoke.mode ?? null,
			ok: smoke.ok ?? null,
			path: reportPath,
			summary: smoke.summary ?? null,
			warnings: smoke.warnings ?? [],
		};
	}
	if (command.exitCode === 0 && smoke?.ok === true) {
		stage.status = "passed";
		stage.classification = "passed";
		stage.detail = `server smoke passed: ${smoke.summary?.checks ?? 0} checks, ${smoke.summary?.warnings ?? 0} warnings`;
	} else if (smoke) {
		stage.status = "failed";
		stage.classification = "land-regression";
		stage.detail = `server smoke failed (exit ${command.exitCode}): ${
			(smoke.checks ?? [])
				.filter((check) => check.required && !check.ok)
				.map((check) => `${check.id}: ${check.detail}`)
				.slice(0, 5)
				.join("; ") || "see report"
		}`;
	} else {
		stage.status = "failed";
		stage.classification = "indeterminate";
		stage.detail = `ServerSmoke exited ${command.exitCode} without JSON output: ${tail(result.stderr || result.stdout, 700)}`;
	}
	return finishStageRecord(stage);
}

// ---------------------------------------------------------------------------
// Preflight and summary aggregation
// ---------------------------------------------------------------------------
+(
	/**
	 * Run the packaged extension conformance scenarios through the canonical
	 * `Maintain Test --Scenario` owner. This stage spawns Maintain, never the app.
	 *
	 * @param {any} context
	 */
	async function runConformanceStage(context) {
		const { options, logsDirectory, reportsDirectory, repositoryRoot } =
			context;
		const stage = createStageRecord("conformance");
		const maintainPath = path.join(
			repositoryRoot,
			"Target",
			"debug",
			"Maintain.exe",
		);
		const packageRoot = options.packageDirectory
			? path.resolve(process.cwd(), options.packageDirectory)
			: null;
		const scenarios = conformanceScenarios(options);
		const manifestPath = context.output.manifestPath;
		const needsPackage = scenarios.some(
			(scenario) => scenario !== "conformance-extension-host-log",
		);
		const needsManifest = scenarios.includes(
			"conformance-extension-suites",
		);
		stage.evidence = {
			maintainBinary: {
				exists: fs.existsSync(maintainPath),
				path: maintainPath,
			},
			manifest: {
				exists: fs.existsSync(manifestPath),
				path: manifestPath,
			},
			packageDirectory: packageRoot,
			scenarios,
		};
		const blockers = [];
		if (!fs.existsSync(maintainPath)) {
			blockers.push({
				code: "maintain-binary-missing",
				message: `Maintain binary not found at ${maintainPath}`,
				remedy: "Build Maintain first: cargo build -p Maintain --bin Maintain --offline",
			});
		}
		if (needsPackage && !packageRoot) {
			blockers.push({
				code: "conformance-package-missing",
				message:
					"No --package <app dir> was given; the packaged conformance scenarios launch the packaged Mountain app through Maintain Test --Scenario",
				remedy: "Package a Tauri profile (for example debug-bundled) and pass --package <package dir with app/Mountain.exe and BUILD.json>",
			});
		}
		if (needsManifest && !fs.existsSync(manifestPath)) {
			blockers.push({
				code: "test-manifest-missing",
				message: `Staged test manifest not found at ${manifestPath}; conformance-extension-suites reads the manifest launch rows`,
				remedy: "Run --prepare first (or pass --out naming the staged tree)",
			});
		}
		const commands = scenarios.map((scenario) => {
			const reportPath = path.join(reportsDirectory, `${scenario}.json`);
			const command = createCommandRecord({
				arguments: [
					"Test",
					"--Scenario",
					scenario,
					...(packageRoot
						? [
								"--Scenario-Argument",
								`package_directory=${packageRoot}`,
							]
						: [
								"--Scenario-Argument",
								"package_directory=<app dir>",
							]),
					...(scenario === "conformance-extension-suites"
						? ["--Scenario-Argument", `manifest=${manifestPath}`]
						: []),
					"--Output",
					reportPath,
				],
				executable: maintainPath,
				name: scenario,
				workingDirectory: repositoryRoot,
			});
			return { command, reportPath, scenario };
		});
		stage.commands = commands.map((entry) => entry.command);
		stage.command = stage.commands[0] ?? null;
		if (blockers.length > 0) {
			return markStageBlocked(stage, blockers);
		}
		if (options.dryRun) {
			stage.status = "planned";
			stage.classification = "planned";
			stage.detail = `dry-run: ${scenarios.length} packaged conformance scenario(s) resolved; Maintain Test --Scenario commands not executed`;
			return finishStageRecord(stage);
		}
		const limit = options.timeout ?? DEFAULT_TIMEOUTS.conformance;
		const entries = [];
		let failed = false;
		for (const { command, reportPath, scenario } of commands) {
			await executeCommand(command, {
				stderrPath: path.join(
					logsDirectory,
					`conformance-${scenario}.stderr.log`,
				),
				stdoutPath: path.join(
					logsDirectory,
					`conformance-${scenario}.stdout.log`,
				),
				timeoutMilliseconds: limit,
			});
			let report = null;
			try {
				report = JSON.parse(fs.readFileSync(reportPath, "utf8"));
			} catch {
				report = null;
			}
			const verdict = report?.verdict ?? null;
			const passed =
				command.exitCode === 0 &&
				!command.timedOut &&
				verdict === "PASS";
			if (!passed) {
				failed = true;
			}
			const entry = {
				exitCode: command.exitCode,
				passed,
				reportPath,
				scenario,
				timedOut: command.timedOut,
				verdict,
			};
			entries.push(entry);
			stage.substeps.push(entry);
		}
		stage.exitCode = stage.commands.at(-1)?.exitCode ?? null;
		stage.timedOut = stage.commands.some((command) => command.timedOut);
		stage.signal =
			stage.commands.find((command) => command.signal)?.signal ?? null;
		stage.report = {
			entries,
			path:
				entries.find((entry) => !entry.passed)?.reportPath ??
				entries.at(-1)?.reportPath ??
				null,
		};
		if (stage.timedOut) {
			stage.status = "timed-out";
			stage.classification = "blocked";
			stage.blockers = [
				{
					code: "stage-timeout",
					message: `conformance exceeded ${limit} ms and was terminated`,
					remedy: "Inspect the conformance logs or rerun with a larger --timeout",
				},
			];
			stage.detail = stage.blockers[0].message;
		} else if (failed) {
			stage.status = "failed";
			stage.classification = "land-regression";
			stage.detail = `conformance scenario(s) failed: ${entries
				.filter((entry) => !entry.passed)
				.map(
					(entry) =>
						`${entry.scenario} exit=${entry.exitCode ?? "-"} verdict=${entry.verdict ?? "-"}`,
				)
				.join("; ")}`;
		} else {
			stage.status = "passed";
			stage.classification = "passed";
			stage.detail = `conformance scenario(s) passed: ${entries.map((entry) => `${entry.scenario} PASS`).join(", ")}`;
		}
		return finishStageRecord(stage);
	}
);

/**
 * @param {any} context
 */
async function collectPreflight(context) {
	const { options, output, repositoryRoot } = context;
	const preflight = {
		activeProcesses: inspectActiveProcesses(),
		browser: null,
		checkedAt: new Date().toISOString(),
		conformance: null,
		electronOracle: null,
		manifest: inspectManifest(output),
		restBinary: inspectTestStageBinary(
			path.join(repositoryRoot, "Target", "debug", "Rest.exe"),
		),
		serverPackage: null,
		testRuntime: inspectTestRuntime(output),
	};
	if (options.stages.includes("electron-oracle")) {
		try {
			preflight.electronOracle = checkElectronOraclePrerequisites({
				landOut: output.outputTree,
				repoRoot: repositoryRoot,
			});
		} catch (error) {
			preflight.electronOracle = {
				error: describeError(error),
				issues: [],
				ok: false,
				warnings: [],
			};
		}
	}
	if (options.stages.includes("browser")) {
		const mode = options.browserMode;
		const replPort = options.replPort;
		const listening = mode === "tauri" ? await checkPort(replPort) : null;
		preflight.browser = {
			browserExecutable:
				mode === "standalone"
					? findBrowser({
							env: process.env,
							explicit: options.browserExecutable ?? null,
						})
					: null,
			listening,
			missingHarness:
				mode === "standalone"
					? missingHarnessFiles(output.outputDirectory)
					: [],
			mode,
			replPort,
		};
	}
	if (options.stages.includes("server-smoke")) {
		preflight.serverPackage = inspectServerPackage(
			options.packageDirectory,
		);
	}
	if (options.stages.includes("conformance")) {
		const maintainPath = path.join(
			repositoryRoot,
			"Target",
			"debug",
			"Maintain.exe",
		);
		preflight.conformance = {
			maintainBinary: {
				exists: fs.existsSync(maintainPath),
				path: maintainPath,
			},
			packageDirectory: options.packageDirectory ?? null,
			scenarios: conformanceScenarios(options),
		};
	}
	return preflight;
}

/**
 * Compute counts, outcome, exit code, failures and blockers. Also refines a
 * failing Node stage with the Electron oracle diff when both ran.
 *
 * @param {any} summary
 * @param {any} options
 */
export function finalizeSummary(summary, options = {}) {
	applyOracleDiffClassification(summary.stages ?? []);
	const stages = summary.stages ?? [];
	const counts = {
		blocked: 0,
		failed: 0,
		passed: 0,
		planned: 0,
		skipped: 0,
		"timed-out": 0,
		total: stages.length,
	};
	const classificationCounts = {
		blocked: 0,
		indeterminate: 0,
		"land-regression": 0,
		passed: 0,
		planned: 0,
		"upstream-baseline": 0,
	};
	for (const stage of stages) {
		counts[stage.status] = (counts[stage.status] ?? 0) + 1;
		classificationCounts[stage.classification] =
			(classificationCounts[stage.classification] ?? 0) + 1;
	}
	const classifications = stages.map((stage) => stage.classification);
	let outcome;
	if (options.dryRun || summary.request?.dryRun) {
		outcome = "planned";
	} else if (
		classifications.some(
			(classification) =>
				classification === "land-regression" ||
				classification === "indeterminate",
		)
	) {
		outcome = "failed";
	} else if (classifications.includes("upstream-baseline")) {
		outcome = "upstream-baseline";
	} else if (classifications.includes("blocked")) {
		outcome = "blocked";
	} else if (
		stages.length > 0 &&
		stages.every(
			(stage) =>
				stage.status === "passed" && stage.classification === "passed",
		)
	) {
		outcome = "passed";
	} else {
		outcome = "indeterminate";
	}
	const exitCode =
		outcome === "passed" || outcome === "planned"
			? 0
			: outcome === "blocked"
				? 3
				: 1;
	const failures = stages
		.filter((stage) =>
			["land-regression", "indeterminate", "upstream-baseline"].includes(
				stage.classification,
			),
		)
		.map((stage) => ({
			classification: stage.classification,
			detail: stage.detail,
			exitCode: stage.exitCode,
			reportPath: stage.report?.path ?? null,
			stage: stage.stage,
		}));
	const blockers = stages.flatMap((stage) =>
		(stage.blockers ?? []).map((blocker) => ({
			code: blocker.code,
			message: blocker.message,
			remedy: blocker.remedy ?? null,
			stage: stage.stage,
		})),
	);
	const suggestedCommands = [
		...new Set(
			blockers
				.map((blocker) => blocker.remedy)
				.filter(
					(remedy) =>
						typeof remedy === "string" &&
						/^(node|pwsh|cargo|LAND_ELECTRON_ORACLE=|\\$env:|cd )/u.test(
							remedy,
						),
				),
		),
	];
	const oracleDiff =
		stages.find((stage) => stage.stage === "electron-oracle")?.evidence
			?.oracleDiff ?? null;
	summary.finishedAt = new Date().toISOString();
	summary.durationMilliseconds = summary.startedAt
		? Date.parse(summary.finishedAt) - Date.parse(summary.startedAt)
		: null;
	summary.generatedAt = summary.finishedAt;
	summary.summary = {
		blockers,
		classificationCounts,
		counts,
		exitCode,
		failures,
		oracleDiff: oracleDiff
			? {
					caseCount: oracleDiff.caseCount,
					categories: oracleDiff.categories,
					landReportPath: oracleDiff.landReportPath,
					landReportSource: oracleDiff.landReportSource,
					path: oracleDiff.path,
				}
			: null,
		outcome,
		suggestedCommands,
	};
	return summary;
}

/**
 * @param {any} summary
 * @returns {string}
 */
export function renderMarkdownSummary(summary) {
	const lines = [];
	const result = summary.summary;
	lines.push(`# Land upstream test automation - ${summary.runID}`);
	lines.push("");
	lines.push(
		`- Outcome: **${result?.outcome ?? "running"}**${result ? ` (exit ${result.exitCode})` : ""}`,
	);
	lines.push(
		`- Started: ${summary.startedAt}; finished: ${summary.finishedAt ?? "(in progress)"}; duration: ${summary.durationMilliseconds ?? "?"} ms`,
	);
	lines.push(
		`- Variant: ${summary.request?.variant}; dry-run: ${String(summary.request?.dryRun)}`,
	);
	lines.push(`- Output tree: \`${summary.request?.outputDirectory}\``);
	lines.push(`- Manifest: \`${summary.request?.manifestPath}\``);
	if (summary.preflight) {
		const binary = summary.preflight.restBinary;
		lines.push(
			`- Rest.exe: exists=${binary.exists} testStage=${String(binary.testStage)} size=${binary.sizeBytes ?? "-"} modified=${binary.modifiedAt ?? "-"} sha256=${binary.sha256 ?? "-"}`,
		);
		lines.push(
			`- Manifest present: ${summary.preflight.manifest?.exists}; active Rest/Maintain processes: ${summary.preflight.activeProcesses?.blocking?.length ?? 0}`,
		);
	}
	lines.push("");
	lines.push("## Stages");
	lines.push("");
	lines.push("| Stage | Status | Classification | Duration (ms) | Detail |");
	lines.push("|---|---|---|---|---|");
	for (const stage of summary.stages ?? []) {
		const detail = String(stage.detail ?? "")
			.replace(/\|/gu, "\\|")
			.replace(/\r?\n/gu, " ");
		lines.push(
			`| ${stage.stage} | ${stage.status} | ${stage.classification} | ${stage.durationMilliseconds ?? "-"} | ${detail.length > 300 ? `${detail.slice(0, 300)}…` : detail} |`,
		);
	}
	if ((summary.stages ?? []).length === 0) {
		lines.push("| (none yet) | | | | |");
	}
	const blockers = result?.blockers ?? [];
	if (blockers.length > 0) {
		lines.push("");
		lines.push("## Blockers");
		lines.push("");
		for (const blocker of blockers) {
			lines.push(
				`- **${blocker.stage}** \`${blocker.code}\`: ${blocker.message}${blocker.remedy ? ` - remedy: ${blocker.remedy}` : ""}`,
			);
		}
	}
	const failures = result?.failures ?? [];
	if (failures.length > 0) {
		lines.push("");
		lines.push("## Failures");
		lines.push("");
		for (const failure of failures) {
			lines.push(
				`- **${failure.stage}** \`${failure.classification}\`: ${failure.detail}${failure.reportPath ? ` - report: \`${failure.reportPath}\`` : ""}`,
			);
		}
	}
	if (result?.oracleDiff) {
		lines.push("");
		lines.push("## Electron oracle diff");
		lines.push("");
		lines.push(`- Diff: \`${result.oracleDiff.path}\``);
		lines.push(
			`- Land report: \`${result.oracleDiff.landReportPath}\` (${result.oracleDiff.landReportSource})`,
		);
		lines.push(
			`- Categories: ${Object.entries(result.oracleDiff.categories ?? {})
				.map(([name, count]) => `${name}=${count}`)
				.join(", ")}`,
		);
	}
	lines.push("");
	lines.push("## Commands");
	lines.push("");
	const commands = (summary.stages ?? []).flatMap((stage) =>
		(stage.commands ?? []).map((command) => ({
			command,
			stage: stage.stage,
		})),
	);
	if (commands.length === 0) {
		lines.push("- (none)");
	} else {
		for (const { command, stage } of commands) {
			const environment = Object.entries(
				command.environmentOverrides ?? {},
			)
				.map(([name, value]) => `${name}=${value}`)
				.join(" ");
			lines.push(
				`- **${stage}**/${command.name}: \`${environment ? `${environment} ` : ""}${command.displayCommand}\` - executed=${command.executed} exit=${command.exitCode ?? "-"}${command.timedOut ? " (timed out)" : ""}`,
			);
		}
	}
	lines.push("");
	return `${lines.join("\n")}\n`;
}

/**
 * @param {any} context
 * @param {any} summary
 */
function persistSummary(context, summary) {
	fs.writeFileSync(
		path.join(context.runDirectory, "summary.json"),
		`${JSON.stringify(summary, null, 2)}\n`,
		"utf8",
	);
	fs.writeFileSync(
		path.join(context.runDirectory, "summary.md"),
		renderMarkdownSummary(summary),
		"utf8",
	);
}

/**
 * @param {any} summary
 * @param {string} summaryPath
 */
function printSummary(summary, summaryPath) {
	const result = summary.summary;
	console.log("");
	console.log(
		`land-test automation ${summary.runID}: ${String(result.outcome).toUpperCase()} (exit ${result.exitCode})`,
	);
	console.log(`report: ${summaryPath}`);
	for (const stage of summary.stages) {
		console.log(
			`  ${stage.stage}: ${stage.status} [${stage.classification}] ${stage.detail}`,
		);
	}
	for (const blocker of result.blockers) {
		console.log(
			`  blocked ${blocker.stage} ${blocker.code}: ${blocker.message}${blocker.remedy ? ` -> ${blocker.remedy}` : ""}`,
		);
	}
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

/**
 * @param {string[]} [argv]
 * @returns {Promise<number>}
 */
export async function main(argv = process.argv.slice(2)) {
	let options;
	try {
		options = parseArguments(argv);
	} catch (error) {
		if (error instanceof UsageError) {
			console.error(`land-test automation: ${error.message}\n\n${USAGE}`);
			return 2;
		}
		throw error;
	}
	if (options.help) {
		console.log(USAGE);
		return 0;
	}

	const startedAt = new Date();
	const runID = startedAt.toISOString().replace(/[:.]/gu, "-");
	const output = resolveOutputDirectory(options.output);
	const runDirectory = options.reportDirectory
		? path.resolve(process.cwd(), options.reportDirectory)
		: path.join(
				REPOSITORY_ROOT,
				"Target",
				"tmp",
				"land-test",
				"automation",
				runID,
			);
	const context = {
		logsDirectory: path.join(runDirectory, "logs"),
		options,
		output,
		reportsDirectory: path.join(runDirectory, "reports"),
		repositoryRoot: REPOSITORY_ROOT,
		runDirectory,
		runID,
		startedAt,
	};
	fs.mkdirSync(context.reportsDirectory, { recursive: true });
	fs.mkdirSync(context.logsDirectory, { recursive: true });

	const summary = {
		generatedAt: startedAt.toISOString(),
		host: {
			nodeExecutable: process.execPath,
			nodeVersion: process.version,
			platform: process.platform,
		},
		preflight: null,
		repositoryRoot: REPOSITORY_ROOT,
		request: {
			browserExecutable: options.browserExecutable ?? null,
			browserMode: options.browserMode,
			conformanceScenarios: options.conformanceScenarios,
			dryRun: options.dryRun,
			grep: options.grep ?? null,
			includeTests: options.includeTests,
			installElectronOracle: options.installElectronOracle,
			jobs: options.jobs,
			landReport: options.landReport ?? null,
			manifestPath: output.manifestPath,
			modules: options.modules,
			nodeRuntime: options.nodeRuntime ?? null,
			oracleRunlist: options.oracleRunlist ?? null,
			outputDirectory: output.outputDirectory,
			outputTree: output.outputTree,
			packageDirectory: options.packageDirectory ?? null,
			replPort: options.replPort,
			serverMode: options.serverMode,
			serverStartupTimeoutMilliseconds: options.serverStartupTimeout,
			stages: options.stages,
			testTimeoutMilliseconds: options.testTimeout ?? null,
			timeoutMilliseconds: options.timeout ?? null,
			variant: options.variant,
		},
		runID,
		schema: SUMMARY_SCHEMA,
		stages: [],
		startedAt: startedAt.toISOString(),
		summary: null,
	};
	context.summary = summary;

	summary.preflight = await collectPreflight(context);
	persistSummary(context, summary);

	for (const stageName of options.stages) {
		// Persist a placeholder before spawning so a killed run still records
		// which stage was in flight in summary.json / summary.md.
		summary.stages.push(createStageRecord(stageName));
		persistSummary(context, summary);
		let record;
		try {
			if (stageName === "prepare") {
				record = await runPrepareStage(context);
			} else if (stageName === "node") {
				record = await runNodeStage(context);
			} else if (stageName === "electron-oracle") {
				record = await runElectronOracleStage(context);
			} else if (stageName === "browser") {
				record = await runBrowserStage(context);
			} else if (stageName === "server-smoke") {
				record = await runServerSmokeStage(context);
			} else if (stageName === "conformance") {
				record = await runConformanceStage(context);
			}
		} catch (error) {
			record = createStageRecord(stageName);
			record.status = "failed";
			record.classification = "indeterminate";
			record.detail = `unexpected automation error: ${error instanceof Error ? (error.stack ?? error.message) : String(error)}`;
			finishStageRecord(record);
		}
		summary.stages[summary.stages.length - 1] = record;
		persistSummary(context, summary);
		console.log(
			`land-test automation: ${stageName} ${record.status} [${record.classification}] ${record.detail}`,
		);
	}

	finalizeSummary(summary, options);
	const summaryPath = path.join(runDirectory, "summary.json");
	persistSummary(context, summary);
	printSummary(summary, summaryPath);
	return summary.summary.exitCode;
}

if (
	(() => {
		try {
			return (
				typeof process.argv[1] === "string" &&
				fs.realpathSync(process.argv[1]) ===
					fs.realpathSync(fileURLToPath(import.meta.url))
			);
		} catch {
			return false;
		}
	})()
) {
	process.exitCode = await main(process.argv.slice(2));
}
