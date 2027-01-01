#!/usr/bin/env node
/**
 * Self-tests for Element/Rest/Test/Upstream/Automate.mjs (the single opt-in
 * automation entry point for the upstream VS Code test stack).
 *
 * Uses only Node built-ins and temp fixtures; never stages, never launches
 * Rest/Maintain/Electron/browser/server, never touches the real staged tree or
 * product source. Run with:
 *
 *   node Element/Rest/Test/Upstream/Automation/selftest.mjs
 */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import net from "node:net";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

import {
	applyOracleDiffClassification,
	checkPort,
	classifyHarnessReport,
	classifyOracleDiff,
	conformanceScenarios,
	createCommandRecord,
	DEFAULT_CONFORMANCE_SCENARIOS,
	executeCommand,
	finalizeSummary,
	formatCommand,
	inspectManifest,
	inspectServerPackage,
	inspectTestRuntime,
	inspectTestStageBinary,
	isFreshFile,
	parseArguments,
	renderMarkdownSummary,
	resolveOutputDirectory,
	snapshotFile,
	STAGES,
	SUMMARY_SCHEMA,
	UsageError,
} from "../Automate.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const CLI = path.resolve(HERE, "..", "Automate.mjs");

const tests = [];
function test(name, fn) {
	tests.push({ fn, name });
}

function tempDirectory(prefix = "land-test-automation-selftest-") {
	return fs.mkdtempSync(path.join(os.tmpdir(), prefix));
}

function write(file, content) {
	fs.mkdirSync(path.dirname(file), { recursive: true });
	fs.writeFileSync(file, content);
}

function removeDirectory(directory) {
	fs.rmSync(directory, {
		force: true,
		maxRetries: 6,
		recursive: true,
		retryDelay: 100,
	});
}

function emptyDiffCategories() {
	return {
		"agree-pass": 0,
		"coverage-mismatch": 0,
		"divergent-failure": 0,
		"filter-or-support": 0,
		"land-divergence": 0,
		"land-not-run": 0,
		"oracle-not-run": 0,
		"oracle-only": 0,
		"shared-candidate": 0,
	};
}

function harnessReport(modules, overrides = {}) {
	return {
		errors: [],
		generatedAt: "2026-12-28T00:00:00.000Z",
		lane: "node",
		manifest: { moduleCount: modules.length, schema: 2 },
		modules,
		nodeVersion: process.version,
		ok: modules.every((module) =>
			["passed", "pending", "filtered", "not_applicable"].includes(
				module.state,
			),
		),
		schema: "land.test.report.v1",
		selection: { grep: null, modules: null },
		target: { manifest: "manifest.json", out: "out/vs" },
		totals: {
			failed: modules.reduce(
				(sum, module) => sum + (module.failed ?? 0),
				0,
			),
			modules: modules.length,
			passed: modules.reduce(
				(sum, module) => sum + (module.passed ?? 0),
				0,
			),
		},
		variant: "Full",
		warnings: [],
		...overrides,
	};
}

function makeSummary(stages, request = {}) {
	return {
		request: { dryRun: false, variant: "Full", ...request },
		schema: SUMMARY_SCHEMA,
		stages,
		startedAt: new Date().toISOString(),
		summary: null,
	};
}

function stageRecord(overrides = {}) {
	return {
		blockers: [],
		classification: "passed",
		command: null,
		commands: [],
		detail: "",
		durationMilliseconds: 1,
		evidence: {},
		exitCode: 0,
		finishedAt: new Date().toISOString(),
		report: null,
		signal: null,
		stage: "node",
		startedAt: new Date().toISOString(),
		status: "passed",
		substeps: [],
		timedOut: false,
		...overrides,
	};
}

// ---------------------------------------------------------------------------
// parseArguments
// ---------------------------------------------------------------------------

test("parseArguments selects stages in fixed order with defaults", () => {
	const savedBrowserMode = process.env.LAND_TEST_BROWSER_MODE;
	const savedReplPort = process.env.LAND_REPL_PORT;
	delete process.env.LAND_TEST_BROWSER_MODE;
	delete process.env.LAND_REPL_PORT;
	try {
		const options = parseArguments(["--node", "--prepare"]);
		assert.deepEqual(options.stages, ["prepare", "node"]);
		assert.equal(options.variant, "Full");
		assert.equal(options.jobs, 1);
		assert.equal(options.serverMode, "auto");
		assert.equal(options.serverStartupTimeout, 60_000);
		assert.equal(options.browserMode, "standalone");
		assert.equal(options.replPort, 5051);
		assert.equal(options.dryRun, false);
		assert.deepEqual(options.modules, []);
		assert.deepEqual(options.conformanceScenarios, []);
		assert.deepEqual(conformanceScenarios(options), [
			...DEFAULT_CONFORMANCE_SCENARIOS,
		]);
	} finally {
		if (savedBrowserMode === undefined) {
			delete process.env.LAND_TEST_BROWSER_MODE;
		} else {
			process.env.LAND_TEST_BROWSER_MODE = savedBrowserMode;
		}
		if (savedReplPort === undefined) {
			delete process.env.LAND_REPL_PORT;
		} else {
			process.env.LAND_REPL_PORT = savedReplPort;
		}
	}
});

test("parseArguments expands --all in fixed stage order", () => {
	assert.deepEqual(parseArguments(["--all"]).stages, [...STAGES]);
});

test("parseArguments selects the conformance stage and repeated scenarios", () => {
	const options = parseArguments([
		"--conformance",
		"--conformance-scenario",
		"conformance-extension-suites",
		"--conformance-scenario=conformance-extension-host-log",
	]);
	assert.deepEqual(options.stages, ["conformance"]);
	assert.deepEqual(options.conformanceScenarios, [
		"conformance-extension-suites",
		"conformance-extension-host-log",
	]);
	assert.deepEqual(conformanceScenarios(options), [
		"conformance-extension-suites",
		"conformance-extension-host-log",
	]);
});

test("parseArguments accepts inline values, repeated modules and passthroughs", () => {
	const options = parseArguments([
		"--node",
		"--variant=Full",
		"--jobs=4",
		"--module",
		"vs/a.test",
		"--module=vs/b.test",
		"--grep=strings",
		"--out=Custom/out/vs",
		"--include-tests",
		"--test-timeout=15000",
		"--timeout=60000",
		"--browser-mode=tauri",
		"--repl-port=5099",
		"--server-mode=node",
		"--package",
		"App",
		"--install-electron-oracle",
		"--oracle-runlist=Oracle/subset.txt",
	]);
	assert.equal(options.variant, "Full");
	assert.equal(options.jobs, 4);
	assert.deepEqual(options.modules, ["vs/a.test", "vs/b.test"]);
	assert.equal(options.grep, "strings");
	assert.equal(options.output, "Custom/out/vs");
	assert.equal(options.includeTests, true);
	assert.equal(options.testTimeout, 15_000);
	assert.equal(options.timeout, 60_000);
	assert.equal(options.browserMode, "tauri");
	assert.equal(options.replPort, 5099);
	assert.equal(options.serverMode, "node");
	assert.equal(options.packageDirectory, "App");
	assert.equal(options.installElectronOracle, true);
	assert.equal(options.oracleRunlist, "Oracle/subset.txt");
});

test("parseArguments rejects invalid usage", () => {
	const invalid = [
		[],
		["--unknown"],
		["--node", "--jobs", "0"],
		["--node", "--jobs", "33"],
		["--node", "--jobs"],
		["--node", "--browser-mode", "nope"],
		["--node", "--server-mode", "nope"],
		["--node", "--timeout", "0"],
		["--node", "--test-timeout", "-1"],
		["--node", "--repl-port", "70000"],
		["--node", "--variant", "  "],
		["--node", "--module", "  "],
		["--conformance", "--conformance-scenario", "  "],
		["--node", "--out", ""],
		["--node", "--oracle-runlist", "  "],
		["--node", "positional"],
		["--node", "--dry-run=yes"],
	];
	for (const argv of invalid) {
		assert.throws(
			() => parseArguments(argv),
			(error) => error instanceof UsageError,
			`expected UsageError for ${JSON.stringify(argv)}`,
		);
	}
});

test("parseArguments returns help without requiring a stage", () => {
	const options = parseArguments(["--help"]);
	assert.equal(options.help, true);
	assert.deepEqual(options.stages, []);
});

// ---------------------------------------------------------------------------
// Path resolution and inspections
// ---------------------------------------------------------------------------

test("resolveOutputDirectory recognizes out, out/vs and land-test directories", () => {
	const root = tempDirectory();
	try {
		const manifest = path.join(
			root,
			"Element",
			"Rest",
			"Target",
			"Microsoft",
			"VSCode",
			"out",
			"vs",
			"land-test",
			"manifest.json",
		);
		write(manifest, JSON.stringify({ modules: [], schema: 2 }));
		const fromOut = resolveOutputDirectory(
			path.join(
				root,
				"Element",
				"Rest",
				"Target",
				"Microsoft",
				"VSCode",
				"out",
			),
			root,
		);
		const fromVs = resolveOutputDirectory(
			path.dirname(path.dirname(manifest)),
			root,
		);
		const fromLandTest = resolveOutputDirectory(
			path.dirname(manifest),
			root,
		);
		const expectedOutput = path.dirname(path.dirname(manifest));
		assert.equal(fromOut.outputDirectory, expectedOutput);
		assert.equal(fromVs.outputDirectory, expectedOutput);
		assert.equal(fromLandTest.outputDirectory, expectedOutput);
		assert.equal(fromOut.outputTree, path.dirname(expectedOutput));
		assert.equal(fromOut.manifestPath, manifest);
		assert.equal(
			resolveOutputDirectory(undefined, root).outputDirectory,
			path.dirname(path.dirname(manifest)),
		);
	} finally {
		removeDirectory(root);
	}
});

test("inspectTestStageBinary detects TestStage, default refusal and unknown binaries", () => {
	const root = tempDirectory();
	try {
		const testStageBinary = path.join(root, "Rest-TestStage.exe");
		write(testStageBinary, `prefix land.test.build.rest suffix`);
		const testStage = inspectTestStageBinary(testStageBinary);
		assert.equal(testStage.exists, true);
		assert.equal(testStage.testStage, true);
		assert.equal(testStage.hasTestStageMarker, true);
		assert.equal(testStage.hasRefusalMarker, false);
		assert.equal(testStage.sha256.length, 64);
		assert.equal(testStage.sizeBytes, fs.statSync(testStageBinary).size);

		const defaultBinary = path.join(root, "Rest-default.exe");
		write(
			defaultBinary,
			"LandTestMode is set but this Rest binary was built without the TestStage feature; rebuild Rest",
		);
		const defaultBuild = inspectTestStageBinary(defaultBinary);
		assert.equal(defaultBuild.testStage, false);
		assert.equal(defaultBuild.hasRefusalMarker, true);

		const unknownBinary = path.join(root, "Rest-unknown.exe");
		write(unknownBinary, "plain binary");
		assert.equal(inspectTestStageBinary(unknownBinary).testStage, null);

		const missing = inspectTestStageBinary(path.join(root, "missing.exe"));
		assert.equal(missing.exists, false);
		assert.equal(missing.testStage, false);
		assert.equal(missing.sha256, null);
	} finally {
		removeDirectory(root);
	}
});

test("inspectManifest counts compiled modules and reports invalid or missing manifests", () => {
	const root = tempDirectory();
	try {
		const outputDirectory = path.join(root, "out", "vs");
		const output = {
			manifestPath: path.join(
				outputDirectory,
				"land-test",
				"manifest.json",
			),
			outputDirectory,
			outputTree: path.join(root, "out"),
		};
		const missing = inspectManifest(output);
		assert.equal(missing.exists, false);
		assert.equal(missing.valid, false);

		write(
			output.manifestPath,
			JSON.stringify({
				build: { artifact: "vs/land-test/test-build.json", schema: 1 },
				generator: "Rest Test::Stage",
				modules: [
					{
						kind: "test",
						layer: "common",
						module: "vs/base/test/common/a.test",
					},
					{
						kind: "test",
						layer: "common",
						module: "vs/base/test/common/b.test",
					},
				],
				roots: ["vs/base/test/common"],
				schema: 2,
			}),
		);
		write(
			path.join(outputDirectory, "base", "test", "common", "a.test.js"),
			"// compiled\n",
		);
		const present = inspectManifest(output);
		assert.equal(present.exists, true);
		assert.equal(present.valid, true);
		assert.equal(present.schema, 2);
		assert.equal(present.generator, "Rest Test::Stage");
		assert.equal(present.moduleCount, 2);
		assert.equal(present.compiledPresentCount, 1);
		assert.equal(present.compiledMissingCount, 1);
		assert.deepEqual(present.compiledMissing, [
			"vs/base/test/common/b.test",
		]);
		assert.equal(present.buildPresent, true);
		assert.equal(present.sha256.length, 64);

		write(output.manifestPath, "{ not json");
		const invalid = inspectManifest(output);
		assert.equal(invalid.exists, true);
		assert.equal(invalid.valid, false);
		assert.ok(invalid.error);

		const runtime = inspectTestRuntime(output);
		assert.equal(runtime.testBuildPresent, false);
		assert.equal(runtime.outTreeRuntimePresent, false);
		assert.equal(runtime.targetRuntimePresent, false);
		write(runtime.testBuildPath, "{}");
		write(runtime.outTreeRuntimePath, "{}");
		write(runtime.targetRuntimePath, "{}");
		const runtimePresent = inspectTestRuntime(output);
		assert.equal(runtimePresent.testBuildPresent, true);
		assert.equal(runtimePresent.outTreeRuntimePresent, true);
		assert.equal(runtimePresent.targetRuntimePresent, true);
	} finally {
		removeDirectory(root);
	}
});

test("inspectServerPackage resolves app directory and package root", () => {
	const root = tempDirectory();
	try {
		const packageRoot = path.join(root, "debug-server-node");
		const appDirectory = path.join(packageRoot, "app");
		write(path.join(appDirectory, "node.exe"), "node");
		write(path.join(appDirectory, "serve.js"), "// serve\n");
		write(
			path.join(packageRoot, "BUILD.json"),
			JSON.stringify({
				createdAt: "2026-12-28T00:00:00.000Z",
				httpEntrypoint: "serve.js",
				httpEntrypointPresent: true,
				profile: "debug-server-node",
				source: "Rest",
				variant: "Node",
			}),
		);
		const fromApp = inspectServerPackage(appDirectory);
		assert.equal(fromApp.ok, true);
		assert.equal(fromApp.appDirectory, appDirectory);
		assert.equal(fromApp.build.variant, "Node");
		const fromRoot = inspectServerPackage(packageRoot);
		assert.equal(fromRoot.ok, true);
		assert.equal(fromRoot.appDirectory, appDirectory);

		const incomplete = inspectServerPackage(path.join(root, "missing"));
		assert.equal(incomplete.provided, true);
		assert.equal(incomplete.ok, false);
		assert.deepEqual(incomplete.missing.sort(), ["node.exe", "serve.js"]);
		const absent = inspectServerPackage(undefined);
		assert.equal(absent.provided, false);
		assert.equal(absent.ok, false);
	} finally {
		removeDirectory(root);
	}
});

test("checkPort reports listening and closed loopback ports", async () => {
	const server = net.createServer();
	await new Promise((resolve, reject) => {
		server.once("error", reject);
		server.listen(0, "127.0.0.1", resolve);
	});
	const port = server.address().port;
	try {
		assert.equal(await checkPort(port, "127.0.0.1", 700), true);
	} finally {
		await new Promise((resolve) => server.close(resolve));
	}
	assert.equal(await checkPort(port, "127.0.0.1", 300), false);
});

// ---------------------------------------------------------------------------
// Command execution
// ---------------------------------------------------------------------------

test("formatCommand quotes arguments with spaces", () => {
	assert.equal(
		formatCommand("node", ["a b", 'c"d', "plain"]),
		'node "a b" "c\\"d" plain',
	);
});

test("executeCommand captures stdout/stderr, exit code and log files", async () => {
	const root = tempDirectory();
	try {
		const record = createCommandRecord({
			arguments: [
				"-e",
				"process.stdout.write('hello'); process.stderr.write('oops'); process.exit(7);",
			],
			executable: process.execPath,
			name: "capture",
			workingDirectory: root,
		});
		assert.equal(record.executed, false);
		const result = await executeCommand(record, {
			stderrPath: path.join(root, "logs", "capture.stderr.log"),
			stdoutPath: path.join(root, "logs", "capture.stdout.log"),
			timeoutMilliseconds: 30_000,
		});
		assert.equal(result.stdout, "hello");
		assert.equal(result.stderr, "oops");
		assert.equal(record.exitCode, 7);
		assert.equal(record.status, "failed");
		assert.equal(record.timedOut, false);
		assert.equal(record.executed, true);
		assert.equal(
			fs.readFileSync(
				path.join(root, "logs", "capture.stdout.log"),
				"utf8",
			),
			"hello",
		);
		assert.equal(
			fs.readFileSync(
				path.join(root, "logs", "capture.stderr.log"),
				"utf8",
			),
			"oops",
		);
	} finally {
		removeDirectory(root);
	}
});

test("executeCommand enforces a wall-clock timeout and terminates the process", async () => {
	const root = tempDirectory();
	try {
		const record = createCommandRecord({
			arguments: ["-e", "setTimeout(() => {}, 30000);"],
			executable: process.execPath,
			name: "timeout",
			workingDirectory: root,
		});
		const startedAt = Date.now();
		await executeCommand(record, {
			stderrPath: path.join(root, "timeout.stderr.log"),
			stdoutPath: path.join(root, "timeout.stdout.log"),
			timeoutMilliseconds: 1200,
		});
		const elapsed = Date.now() - startedAt;
		assert.equal(record.timedOut, true);
		assert.equal(record.status, "timed-out");
		assert.ok(
			elapsed < 20_000,
			`expected quick termination, took ${elapsed} ms`,
		);
	} finally {
		removeDirectory(root);
	}
});

// ---------------------------------------------------------------------------
// Classification and summary aggregation
// ---------------------------------------------------------------------------

test("classifyHarnessReport distinguishes pass, load defect, test failure and missing report", () => {
	assert.equal(
		classifyHarnessReport(
			harnessReport([
				{ module: "vs/a.test", passed: 3, state: "passed" },
			]),
			0,
		).classification,
		"passed",
	);

	const loadDefect = classifyHarnessReport(
		harnessReport([{ failed: 1, module: "vs/b.test", state: "error" }]),
		1,
	);
	assert.equal(loadDefect.classification, "land-regression");
	assert.equal(loadDefect.failingModules.length, 1);

	const testFailure = classifyHarnessReport(
		harnessReport([
			{
				failed: 2,
				failures: [{ message: "boom", title: "fails", type: "test" }],
				module: "vs/c.test",
				state: "failed",
			},
		]),
		1,
	);
	assert.equal(testFailure.classification, "indeterminate");
	assert.match(
		testFailure.detail,
		/not classified by the applicability overlay/u,
	);

	assert.equal(
		classifyHarnessReport(null, 1).classification,
		"indeterminate",
	);
	assert.equal(
		classifyHarnessReport(harnessReport([]), 3).classification,
		"blocked",
	);
});

test("classifyOracleDiff maps category counts to the three failure classes", () => {
	assert.equal(
		classifyOracleDiff({ ...emptyDiffCategories(), "agree-pass": 5 })
			.classification,
		"passed",
	);
	assert.equal(
		classifyOracleDiff({ ...emptyDiffCategories(), "shared-candidate": 2 })
			.classification,
		"upstream-baseline",
	);
	assert.equal(
		classifyOracleDiff({ ...emptyDiffCategories(), "oracle-only": 1 })
			.classification,
		"upstream-baseline",
	);
	assert.equal(
		classifyOracleDiff({ ...emptyDiffCategories(), "divergent-failure": 1 })
			.classification,
		"upstream-baseline",
	);
	assert.equal(
		classifyOracleDiff({ ...emptyDiffCategories(), "land-divergence": 1 })
			.classification,
		"land-regression",
	);
	assert.equal(
		classifyOracleDiff({
			...emptyDiffCategories(),
			"land-divergence": 1,
			"shared-candidate": 2,
		}).classification,
		"land-regression",
	);
	assert.equal(
		classifyOracleDiff({ ...emptyDiffCategories(), "coverage-mismatch": 1 })
			.classification,
		"indeterminate",
	);
	assert.equal(
		classifyOracleDiff({
			...emptyDiffCategories(),
			"agree-pass": 88,
			"land-not-run": 6,
			"oracle-not-run": 3348,
		}).classification,
		"passed",
	);
});

test("snapshotFile detects a fresh rewrite and a stale unchanged report", () => {
	const root = tempDirectory();
	try {
		const file = path.join(root, "report.json");
		const missing = snapshotFile(file);
		assert.equal(missing.exists, false);
		write(file, '{"v":1}');
		const first = snapshotFile(file);
		assert.equal(first.exists, true);
		assert.equal(first.sha256.length, 64);
		const unchanged = snapshotFile(file);
		assert.equal(unchanged.sha256, first.sha256);
		assert.equal(isFreshFile(missing, first), true);
		assert.equal(isFreshFile(first, unchanged), false);
		write(file, '{"v":2}');
		const rewritten = snapshotFile(file);
		assert.notEqual(rewritten.sha256, first.sha256);
		assert.equal(isFreshFile(first, rewritten), true);
	} finally {
		removeDirectory(root);
	}
});

test("applyOracleDiffClassification refines a failing node stage from the oracle diff", () => {
	const sharedStages = [
		stageRecord({
			classification: "indeterminate",
			detail: "failing tests",
			stage: "node",
			status: "failed",
		}),
		stageRecord({
			evidence: {
				oracleDiff: {
					categories: {
						...emptyDiffCategories(),
						"shared-candidate": 1,
					},
				},
			},
			stage: "electron-oracle",
		}),
	];
	applyOracleDiffClassification(sharedStages);
	assert.equal(sharedStages[0].classification, "upstream-baseline");
	assert.equal(
		sharedStages[0].evidence.classificationRefinedBy,
		"electron-oracle-diff",
	);

	const divergenceStages = [
		stageRecord({
			classification: "indeterminate",
			detail: "failing tests",
			stage: "node",
			status: "failed",
		}),
		stageRecord({
			evidence: {
				oracleDiff: {
					categories: {
						...emptyDiffCategories(),
						"land-divergence": 1,
					},
				},
			},
			stage: "electron-oracle",
		}),
	];
	applyOracleDiffClassification(divergenceStages);
	assert.equal(divergenceStages[0].classification, "land-regression");

	const loadDefectStages = [
		stageRecord({
			classification: "land-regression",
			detail: "module failed to load",
			stage: "node",
			status: "failed",
		}),
		stageRecord({
			evidence: {
				oracleDiff: {
					categories: {
						...emptyDiffCategories(),
						"shared-candidate": 1,
					},
				},
			},
			stage: "electron-oracle",
		}),
	];
	applyOracleDiffClassification(loadDefectStages);
	assert.equal(loadDefectStages[0].classification, "land-regression");
});

test("finalizeSummary computes outcome, exit code, failures, blockers and commands", () => {
	const passed = finalizeSummary(
		makeSummary([stageRecord({ stage: "node" })]),
		{ dryRun: false },
	);
	assert.equal(passed.summary.outcome, "passed");
	assert.equal(passed.summary.exitCode, 0);
	assert.equal(passed.summary.counts.passed, 1);
	assert.equal(passed.summary.classificationCounts.passed, 1);

	const regression = finalizeSummary(
		makeSummary([
			stageRecord({
				classification: "land-regression",
				detail: "module error",
				stage: "node",
				status: "failed",
			}),
		]),
		{ dryRun: false },
	);
	assert.equal(regression.summary.outcome, "failed");
	assert.equal(regression.summary.exitCode, 1);
	assert.equal(regression.summary.failures.length, 1);
	assert.equal(
		regression.summary.failures[0].classification,
		"land-regression",
	);

	const baseline = finalizeSummary(
		makeSummary([
			stageRecord({
				classification: "upstream-baseline",
				detail: "shared candidate",
				stage: "electron-oracle",
				status: "failed",
			}),
		]),
		{ dryRun: false },
	);
	assert.equal(baseline.summary.outcome, "upstream-baseline");
	assert.equal(baseline.summary.exitCode, 1);

	const blocked = finalizeSummary(
		makeSummary([
			stageRecord({
				blockers: [
					{
						code: "manifest-missing",
						message: "missing",
						remedy: "node Element/Rest/Test/Upstream/Automate.mjs --prepare",
					},
				],
				classification: "blocked",
				detail: "manifest-missing: missing",
				stage: "node",
				status: "blocked",
			}),
			stageRecord({ stage: "prepare", status: "passed" }),
		]),
		{ dryRun: false },
	);
	assert.equal(blocked.summary.outcome, "blocked");
	assert.equal(blocked.summary.exitCode, 3);
	assert.equal(blocked.summary.blockers.length, 1);
	assert.deepEqual(blocked.summary.suggestedCommands, [
		"node Element/Rest/Test/Upstream/Automate.mjs --prepare",
	]);

	const planned = finalizeSummary(
		makeSummary(
			[
				stageRecord({
					classification: "planned",
					stage: "node",
					status: "planned",
				}),
			],
			{
				dryRun: true,
			},
		),
		{ dryRun: true },
	);
	assert.equal(planned.summary.outcome, "planned");
	assert.equal(planned.summary.exitCode, 0);
});

test("finalizeSummary refines node failure from oracle diff in the same run", () => {
	const summary = makeSummary([
		stageRecord({
			classification: "indeterminate",
			detail: "failing tests",
			stage: "node",
			status: "failed",
		}),
		stageRecord({
			classification: "upstream-baseline",
			evidence: {
				oracleDiff: {
					caseCount: 1,
					categories: {
						...emptyDiffCategories(),
						"shared-candidate": 1,
					},
					landReportPath: "node.report.json",
					landReportSource: "this-run-node",
					path: "electron-oracle.diff.json",
				},
			},
			stage: "electron-oracle",
			status: "failed",
		}),
	]);
	finalizeSummary(summary, { dryRun: false });
	assert.equal(summary.stages[0].classification, "upstream-baseline");
	assert.equal(summary.summary.outcome, "upstream-baseline");
	assert.equal(summary.summary.oracleDiff.categories["shared-candidate"], 1);
});

test("renderMarkdownSummary includes outcome, stages, blockers and commands", () => {
	const summary = makeSummary([
		stageRecord({
			blockers: [
				{
					code: "manifest-missing",
					message: "Staged test manifest not found",
					remedy: "Stage the test tree",
				},
			],
			classification: "blocked",
			commands: [
				{
					displayCommand: "node Run.mjs --lane node",
					environmentOverrides: {},
					executed: false,
					exitCode: null,
					name: "node",
					timedOut: false,
				},
			],
			detail: "manifest-missing: Staged test manifest not found",
			stage: "node",
			status: "blocked",
		}),
	]);
	finalizeSummary(summary, { dryRun: false });
	const markdown = renderMarkdownSummary(summary);
	assert.match(markdown, /Outcome: \*\*blocked\*\* \(exit 3\)/u);
	assert.match(markdown, /\| node \| blocked \| blocked \|/u);
	assert.match(markdown, /## Blockers/u);
	assert.match(markdown, /manifest-missing/u);
	assert.match(markdown, /node Run\.mjs --lane node/u);
});

// ---------------------------------------------------------------------------
// CLI smoke (temp report directory; nothing staged or launched)
// ---------------------------------------------------------------------------

test("CLI help exits 0 and usage errors exit 2", () => {
	const help = spawnSync(process.execPath, [CLI, "--help"], {
		encoding: "utf8",
		timeout: 30_000,
	});
	assert.equal(help.status, 0);
	assert.match(help.stdout, /^Usage:/u);

	const usage = spawnSync(process.execPath, [CLI], {
		encoding: "utf8",
		timeout: 30_000,
	});
	assert.equal(usage.status, 2);
	assert.match(usage.stderr, /select at least one stage/u);
});

test("CLI dry-run against a missing manifest writes summary.json and summary.md", () => {
	const root = tempDirectory();
	try {
		const reportDirectory = path.join(root, "run");
		const result = spawnSync(
			process.execPath,
			[
				CLI,
				"--node",
				"--dry-run",
				"--out",
				path.join(root, "out", "vs"),
				"--report-directory",
				reportDirectory,
			],
			{ encoding: "utf8", timeout: 60_000 },
		);
		assert.equal(result.status, 0, result.stderr);
		const summaryPath = path.join(reportDirectory, "summary.json");
		assert.equal(fs.existsSync(summaryPath), true);
		assert.equal(
			fs.existsSync(path.join(reportDirectory, "summary.md")),
			true,
		);
		const summary = JSON.parse(fs.readFileSync(summaryPath, "utf8"));
		assert.equal(summary.schema, SUMMARY_SCHEMA);
		assert.equal(summary.request.dryRun, true);
		assert.deepEqual(summary.request.stages, ["node"]);
		assert.equal(summary.stages[0].stage, "node");
		assert.equal(summary.stages[0].status, "blocked");
		assert.equal(summary.summary.outcome, "planned");
		assert.equal(summary.summary.exitCode, 0);
		assert.equal(summary.stages[0].blockers[0].code, "manifest-missing");
		assert.match(
			summary.stages[0].command.displayCommand,
			/Run\.mjs --lane node/u,
		);
	} finally {
		removeDirectory(root);
	}
});

// ---------------------------------------------------------------------------
// Runner
// ---------------------------------------------------------------------------

let passed = 0;
let failed = 0;
for (const { fn, name } of tests) {
	try {
		await fn();
		passed++;
		console.log(`ok - ${name}`);
	} catch (error) {
		failed++;
		console.error(`not ok - ${name}`);
		console.error(
			error instanceof Error
				? (error.stack ?? error.message)
				: String(error),
		);
	}
}
console.log(
	`${passed}/${tests.length} self-tests passed${failed > 0 ? `, ${failed} failed` : ""}`,
);
process.exitCode = failed === 0 ? 0 : 1;
