#!/usr/bin/env node
// Element/Rest/Test/Upstream/ServerSmoke.mjs — HTTP smoke test for a packaged
// Land Node/Browser server variant (Rest's server artifact; owner-local script).
//
// Starts <package>\node.exe serve.js with the exact R1/R2 flag set from
// Element/Mountain/Configuration/Source/ProcessManagement/ServerManagement/Endpoint/Args.rs,
// with `Smoke=1` in the inherited environment so the authored `serve.js`
// (`Artifact/Server/Serve.ts`) appends `--enable-smoke-test-driver` (the same
// opt-in Mountain and Wind use). For node/browser modes it waits for GET / to
// answer 200, verifies the workbench shell, static assets, builtin extension
// assets and CEL/scanner markers; headless mode has no workbench by design and
// checks the listening port, the WebSocket upgrade and the extension-host log
// instead. It also verifies the packaged server layout upstream
// `playwrightBrowser.ts` needs (`out/server-main.js`, `workbench.html`,
// `bin/<serverApplicationName>.cmd`) and the smoke-test-driver development
// option in the served configuration. Then it kills the server and confirms
// the loopback port is closed again.
//
// No dependencies. Requires Node >= 18 (global fetch); Node 22/24 recommended.
// The script is Windows-oriented (node.exe, taskkill) but the HTTP checks are
// platform-neutral. It never launches Mountain/Tauri or a build, and it only
// runs when explicitly invoked (never from a package lifecycle hook or a
// default build).
import { spawn, spawnSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import net from "node:net";
import os from "node:os";
import path from "node:path";
import process from "node:process";

const VERSION = "1.0.0";
const DEFAULT_TIMEOUT_MS = 60_000;
const HEALTH_POLL_MS = 250;
const LOG_LIMIT = 2_000_000;

const EXPECTED_BY_MODE = {
	browser: {
		profiles: ["web-browser", "web-browser-reactor"],
		variants: ["ServerBrowser", "Browser"],
	},
	// Headless profiles have `Workbench=None` and `Product=ExtensionHost`; the
	// Node server hosts the extension host and WebSocket upgrade with no
	// workbench page, so no GET / or workbench-asset checks apply.
	headless: {
		profiles: [
			"debug-headless",
			"debug-headless-reactor",
			"production-headless",
			"production-headless-reactor",
		],
		variants: ["Headless", "Node", "ServerNode"],
	},
	// `Build-Profile.ps1` passes the matrix preset (`ServerNode` /
	// `ServerBrowser`) as the package variant while manual packaging (and the
	// legacy matrix) passes the short `Node` / `Browser` names. Accept both so
	// a correct package is not rejected for naming alone.
	node: {
		profiles: [
			"debug-server-node",
			"debug-server-node-reactor",
			"production-server-node",
			"production-server-node-reactor",
		],
		variants: ["ServerNode", "Node"],
	},
};

const USAGE = `ServerSmoke.mjs ${VERSION} — packaged Land Node/Browser server HTTP smoke

Usage:
  node Element/Rest/Test/Upstream/ServerSmoke.mjs --package <app dir> [options]

Options:
  --package <dir>     Packaged app directory containing node.exe and serve.js
                      (a package root containing app\\ is also accepted).
  --mode <mode>       node | browser | headless | auto   (default: auto; auto reads BUILD.json
                      beside app\\ and falls back to the path)
  --port <n>          Loopback port for the server (default: 0 = pick a free port)
  --timeout <ms>      Startup timeout for health + "Extension host agent started"
                      (default: ${DEFAULT_TIMEOUT_MS})
  --json              Print one JSON result object and nothing else on stdout
  --keep-data-dir     Do not delete the temporary --server-data-dir
  --help, -h          Show this help

Exit codes: 0 all required checks passed, 1 a check failed, 2 usage/setup error.

The server is always started as:
  node.exe serve.js --start-server --host 127.0.0.1 --port <port>
    --without-connection-token --accept-server-license-terms
    --server-data-dir <temp dir>
with cwd = <app dir>. The server is killed before the script returns.
`;

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

function isPortOpen(port, host = "127.0.0.1", timeoutMs = 700) {
	return new Promise((resolve) => {
		const socket = net.connect({ host, port });
		let settled = false;
		const done = (open) => {
			if (settled) return;
			settled = true;
			socket.destroy();
			resolve(open);
		};
		socket.setTimeout(timeoutMs);
		socket.once("connect", () => done(true));
		socket.once("timeout", () => done(false));
		socket.once("error", () => done(false));
	});
}

// Raw WebSocket upgrade probe: no dependency, no frame I/O. The upstream
// server upgrades any path and then waits for the persistent protocol
// handshake, so a `101 Switching Protocols` response proves the HTTP server's
// `upgrade` listener is wired and the `--without-connection-token` flag was
// accepted. The socket is destroyed immediately after the response headers.
function probeWebSocketUpgrade(port, host = "127.0.0.1", timeoutMs = 5000) {
	return new Promise((resolve) => {
		const socket = net.connect({ host, port });
		let settled = false;
		let text = "";
		const finish = (result) => {
			if (settled) return;
			settled = true;
			socket.destroy();
			resolve(result);
		};
		socket.setTimeout(timeoutMs);
		socket.once("connect", () => {
			socket.write(
				`GET / HTTP/1.1\r\nHost: ${host}:${port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: ${randomBytes(16).toString("base64")}\r\nSec-WebSocket-Version: 13\r\n\r\n`,
			);
		});
		socket.on("data", (chunk) => {
			text += chunk.toString("latin1");
			const end = text.indexOf("\r\n\r\n");
			if (end < 0) return;
			const statusLine = text.slice(0, text.indexOf("\r\n"));
			const match = /^HTTP\/\d(?:\.\d)?\s+(\d{3})/.exec(statusLine);
			finish({
				headers: text.slice(0, end),
				status: match ? Number(match[1]) : 0,
				statusLine,
			});
		});
		socket.once("timeout", () =>
			finish({ headers: "", status: 0, statusLine: "timeout" }),
		);
		socket.once("error", (error) =>
			finish({ headers: "", status: 0, statusLine: error.message }),
		);
	});
}

function inferMode(build, appDir) {
	const haystack =
		`${build?.variant ?? ""} ${build?.profile ?? ""} ${appDir}`.toLowerCase();
	if (/headless/.test(haystack)) return "headless";
	if (/browser|web-browser/.test(haystack)) return "browser";
	if (/node|debug-server-node/.test(haystack)) return "node";
	return "unknown";
}

function hasMagic(buffer, hexes) {
	return hexes.includes(buffer.subarray(0, 4).toString("hex"));
}

function extractAssetRefs(html, baseURL) {
	const refs = [];
	const seen = new Set();
	const origin = new URL(baseURL).origin;
	let match;
	while (
		(match = /\b(?:href|src)\s*=\s*(?:"([^"]*)"|'([^']*)')/gi.exec(
			html,
		)) !== null
	) {
		const raw = (match[1] ?? match[2] ?? "").trim();
		if (
			!raw ||
			raw.startsWith("#") ||
			raw.startsWith("data:") ||
			raw.startsWith("blob:") ||
			raw.startsWith("javascript:") ||
			raw.includes("{{")
		)
			continue;
		let url;
		try {
			url = new URL(raw, baseURL);
		} catch {
			continue;
		}
		if (url.origin !== origin) continue;
		if (seen.has(url.href)) continue;
		seen.add(url.href);
		refs.push({ raw, url: url.href });
	}
	return refs;
}

async function main() {
	let args;
	try {
		args = ((argv) => {
			const out = {
				help: false,
				json: false,
				keepDataDir: false,
				mode: "auto",
				package: null,
				port: 0,
				timeout: DEFAULT_TIMEOUT_MS,
			};
			for (let i = 0; i < argv.length; i++) {
				const arg = argv[i];
				const eq = arg.indexOf("=");
				const key = eq >= 0 ? arg.slice(0, eq) : arg;
				const inline = eq >= 0 ? arg.slice(eq + 1) : null;
				const value = () => {
					if (inline !== null) return inline;
					if (i + 1 >= argv.length)
						throw new Error(`Missing value for ${key}`);
					return argv[++i];
				};
				switch (key) {
					case "--package":
						out.package = value();
						break;
					case "--mode":
						out.mode = value().toLowerCase();
						break;
					case "--port":
						out.port = Number(value());
						break;
					case "--timeout":
						out.timeout = Number(value());
						break;
					case "--json":
						out.json = true;
						break;
					case "--keep-data-dir":
						out.keepDataDir = true;
						break;
					case "--help":
					case "-h":
						out.help = true;
						break;
					default:
						throw new Error(`Unknown option: ${key}`);
				}
			}
			if (out.help) return out;
			if (!out.package) throw new Error("--package is required");
			if (!["auto", "node", "browser", "headless"].includes(out.mode)) {
				throw new Error(
					`--mode must be node, browser, headless or auto (got ${out.mode})`,
				);
			}
			if (
				!Number.isInteger(out.port) ||
				out.port < 0 ||
				out.port > 65535
			) {
				throw new Error(
					`--port must be an integer 0..65535 (got ${out.port})`,
				);
			}
			if (!Number.isFinite(out.timeout) || out.timeout < 1000) {
				throw new Error(
					`--timeout must be a number >= 1000 ms (got ${out.timeout})`,
				);
			}
			return out;
		})(process.argv.slice(2));
	} catch (error) {
		console.error(`server-smoke: ${error.message}\n\n${USAGE}`);
		process.exit(2);
	}
	if (args.help) {
		console.log(USAGE);
		return 0;
	}

	const startedAt = Date.now();
	const appDir = ((packageArg) => {
		const abs = path.resolve(packageArg);
		if (
			existsSync(path.join(abs, "serve.js")) &&
			existsSync(path.join(abs, "node.exe"))
		)
			return abs;
		const nested = path.join(abs, "app");
		if (
			existsSync(path.join(nested, "serve.js")) &&
			existsSync(path.join(nested, "node.exe"))
		)
			return nested;
		return abs;
	})(args.package);
	const nodeExe = path.join(appDir, "node.exe");
	const serveJs = path.join(appDir, "serve.js");
	const packageRoot = path.dirname(appDir);
	const buildPath = path.join(packageRoot, "BUILD.json");
	const checks = [];
	const warnings = [];
	const addCheck = (id, ok, required, detail, extra = {}) => {
		checks.push({ id, ok: Boolean(ok), required, detail, ...extra });
	};

	// ---- package metadata / mode ------------------------------------------------
	let build = null;
	if (existsSync(buildPath)) {
		try {
			build = JSON.parse(readFileSync(buildPath, "utf8"));
		} catch (error) {
			warnings.push(`BUILD.json is not valid JSON: ${error.message}`);
		}
	}
	const resolvedMode =
		args.mode === "auto" ? inferMode(build, appDir) : args.mode;
	const expected = EXPECTED_BY_MODE[resolvedMode] ?? null;
	const isHeadless = resolvedMode === "headless";

	const layoutOk = existsSync(nodeExe) && existsSync(serveJs);
	addCheck(
		"package-layout",
		layoutOk,
		true,
		layoutOk
			? `node.exe + serve.js found in ${appDir}`
			: `missing ${existsSync(nodeExe) ? "" : "node.exe "}${existsSync(serveJs) ? "" : "serve.js"} in ${appDir}`,
		{ appDir, nodeExe, serveJs },
	);

	// ---- packaged server readiness (upstream playwrightBrowser.ts layout) ------
	const serverMain = path.join(appDir, "out", "server-main.js");
	const workbenchHtml = path.join(
		appDir,
		"out",
		"vs",
		"code",
		"browser",
		"workbench",
		"workbench.html",
	);
	const serverMainOk = existsSync(serverMain);
	addCheck(
		"out-server-main",
		serverMainOk,
		true,
		serverMainOk
			? `out/server-main.js present (${serverMain})`
			: `missing ${serverMain}; serve.js imports ./out/server-main.js`,
	);
	const workbenchHtmlOk = existsSync(workbenchHtml);
	addCheck(
		"workbench-html",
		workbenchHtmlOk,
		!isHeadless,
		workbenchHtmlOk
			? `out/vs/code/browser/workbench/workbench.html present (${workbenchHtml})`
			: `missing ${workbenchHtml}; webClientServer serves -dev.html or this file and prints "Web UI available at" only when it exists`,
	);

	// The upstream browser automation launches `bin/<serverApplicationName>.cmd`
	// (or extensionless POSIX launcher) with the name read from product.json.
	let productApplicationName = null;
	try {
		const productPath = path.join(appDir, "product.json");
		if (existsSync(productPath)) {
			productApplicationName =
				JSON.parse(readFileSync(productPath, "utf8"))
					.serverApplicationName ?? null;
		}
	} catch (error) {
		warnings.push(
			`product.json is not readable for serverApplicationName: ${error.message}`,
		);
	}
	const launcherCandidates = [
		...(productApplicationName ? [productApplicationName] : []),
		"fiddee-server",
		"code-server-oss",
	];
	const launcherFound = launcherCandidates.find(
		(name) =>
			existsSync(path.join(appDir, "bin", `${name}.cmd`)) ||
			existsSync(path.join(appDir, "bin", name)),
	);
	addCheck(
		"launcher-wrapper",
		Boolean(launcherFound),
		true,
		launcherFound
			? `bin/${launcherFound}.cmd + bin/${launcherFound} present${productApplicationName ? ` (product.json serverApplicationName=${productApplicationName})` : " (no product.json serverApplicationName)"}`
			: `missing bin/<serverApplicationName>.cmd for ${launcherCandidates.join(", ")} in ${path.join(appDir, "bin")}; upstream playwrightBrowser.ts launches codePath/bin/<serverApplicationName>.cmd`,
		{ launcherFound: launcherFound ?? null, productApplicationName },
	);
	if (build) {
		const problems = [];
		if (build.source && build.source !== "Rest")
			problems.push(`source=${build.source} (expected Rest)`);
		if (
			build.httpEntrypointPresent === false ||
			build.httpEntrypoint !== "serve.js"
		) {
			problems.push(
				`httpEntrypoint=${build.httpEntrypoint ?? "null"}/${build.httpEntrypointPresent}`,
			);
		}
		if (expected) {
			// A package manifest may carry legacy test-build evidence
			// (`buildKind=test` or `testBuild`); the typed package owner derives
			// `buildKind=product` with `test: null`. Accept `RestTest` alongside
			// the route preset names when that evidence is present.
			const testBuild =
				build.buildKind === "test" || Boolean(build.testBuild);
			const acceptedVariants = [
				...expected.variants,
				...(testBuild ? ["RestTest"] : []),
			];
			if (
				!acceptedVariants.some(
					(variant) =>
						variant.toLowerCase() ===
						String(build.variant ?? "").toLowerCase(),
				)
			) {
				problems.push(
					`variant=${build.variant} (expected ${acceptedVariants.join(" or ")} for --mode ${resolvedMode})`,
				);
			}
			if (!expected.profiles.includes(String(build.profile ?? ""))) {
				problems.push(
					`profile=${build.profile} (expected ${expected.profiles.join(" or ")} for --mode ${resolvedMode})`,
				);
			}
		}
		addCheck(
			"build-metadata",
			problems.length === 0,
			true,
			problems.length === 0
				? `BUILD.json: source=${build.source} variant=${build.variant} flavor=${build.flavor} profile=${build.profile} createdAt=${build.createdAt}`
				: problems.join("; "),
			{ buildPath, commit: build.commit, createdAt: build.createdAt },
		);
	} else {
		addCheck(
			"build-metadata",
			true,
			false,
			`no BUILD.json beside app\\ (${buildPath}); mode=${resolvedMode}`,
		);
	}

	const result = {
		appDir,
		checks,
		dataDir: null,
		durationMs: 0,
		expected: expected ?? null,
		mode: resolvedMode,
		ok: false,
		packageRoot,
		port: args.port || null,
		requestedMode: args.mode,
		root: null,
		script: "server-smoke.mjs",
		server: null,
		startedAt: new Date(startedAt).toISOString(),
		url: null,
		version: VERSION,
		warnings,
		websocket: null,
	};

	if (!layoutOk) {
		result.durationMs = Date.now() - startedAt;
		return finish(result, args, null, null);
	}

	// ---- port selection ---------------------------------------------------------
	let port = args.port;
	if (port === 0) {
		try {
			port = await (async (exclude = new Set()) => {
				for (let attempt = 0; attempt < 20; attempt++) {
					const port = await new Promise((resolve, reject) => {
						const srv = net.createServer();
						srv.unref();
						srv.once("error", reject);
						srv.listen(0, "127.0.0.1", () => {
							const address = srv.address();
							const found =
								typeof address === "object" && address
									? address.port
									: 0;
							srv.close(() => resolve(found));
						});
					});
					if (port > 0 && !exclude.has(port)) return port;
				}
				throw new Error("Could not pick a free loopback port");
			})();
		} catch (error) {
			addCheck("port-selection", false, true, error.message);
			result.durationMs = Date.now() - startedAt;
			return finish(result, args, null, null);
		}
	} else if (await isPortOpen(port)) {
		addCheck(
			"port-selection",
			false,
			true,
			`port ${port} is already in use on 127.0.0.1; refusing to test another process`,
		);
		result.port = port;
		result.durationMs = Date.now() - startedAt;
		return finish(result, args, null, null);
	}
	result.port = port;
	const baseURL = `http://127.0.0.1:${port}/`;
	result.url = baseURL;

	let dataDir;
	try {
		dataDir = await mkdtemp(path.join(os.tmpdir(), "land-server-smoke-"));
	} catch (error) {
		addCheck(
			"data-dir",
			false,
			true,
			`could not create temp dir: ${error.message}`,
		);
		result.durationMs = Date.now() - startedAt;
		return finish(result, args, null, null);
	}
	result.dataDir = dataDir;

	// ---- spawn server -----------------------------------------------------------
	const serverArgs = [
		"serve.js",
		"--start-server",
		"--host",
		"127.0.0.1",
		"--port",
		String(port),
		"--without-connection-token",
		"--accept-server-license-terms",
		"--server-data-dir",
		dataDir,
	];
	let child;
	let logText = "";
	let exitInfo = null;
	const appendLog = (chunk) => {
		logText += chunk.toString();
		if (logText.length > LOG_LIMIT)
			logText = logText.slice(-Math.floor(LOG_LIMIT * 0.75));
	};
	try {
		child = spawn(nodeExe, serverArgs, {
			cwd: appDir,
			// `Smoke=1` is the same opt-in Mountain (Args::Fn) and Wind
			// (ResolveSmokeTestDriver) honor; authored serve.js appends
			// `--enable-smoke-test-driver` before loading out/server-main.js.
			env: { ...process.env, Smoke: "1" },
			stdio: ["ignore", "pipe", "pipe"],
			windowsHide: true,
		});
		child.stdout.on("data", appendLog);
		child.stderr.on("data", appendLog);
		child.on("error", (error) => {
			appendLog(`\n[spawn error] ${error.message}\n`);
		});
		child.on("exit", (code, signal) => {
			exitInfo = { at: Date.now(), code, signal };
		});
	} catch (error) {
		addCheck("spawn", false, true, `spawn failed: ${error.message}`);
		result.durationMs = Date.now() - startedAt;
		return finish(result, args, null, dataDir);
	}
	result.server = {
		commandLine: [nodeExe, ...serverArgs],
		pid: child.pid ?? null,
	};

	const healthDeadline = Date.now() + args.timeout;
	let healthOk = false;
	let lastHealthError = "no response yet";
	let lastStatus = null;
	while (Date.now() < healthDeadline && !exitInfo) {
		if (isHeadless) {
			// Headless: no workbench page to answer 200; the server is ready
			// when the loopback port accepts connections.
			if (await isPortOpen(port)) {
				healthOk = true;
				break;
			}
			lastHealthError = "loopback port is not accepting connections yet";
			await sleep(HEALTH_POLL_MS);
			continue;
		}
		try {
			const response = await fetch(baseURL, {
				redirect: "manual",
				signal: AbortSignal.timeout(2000),
			});
			lastStatus = response.status;
			await response.arrayBuffer().catch(() => {});
			if (response.status === 200) {
				healthOk = true;
				break;
			}
			lastHealthError = `GET / returned HTTP ${response.status}`;
		} catch (error) {
			lastHealthError = error.message;
		}
		await sleep(HEALTH_POLL_MS);
	}
	let markerSeen = logText.includes("Extension host agent started");
	while (
		healthOk &&
		!markerSeen &&
		Date.now() < healthDeadline &&
		!exitInfo
	) {
		await sleep(200);
		markerSeen = logText.includes("Extension host agent started");
	}

	// ---- HTTP checks ------------------------------------------------------------
	const httpGet = async (pathOrURL) => {
		const url = new URL(pathOrURL, baseURL).href;
		try {
			const response = await fetch(url, {
				redirect: "manual",
				signal: AbortSignal.timeout(10_000),
			});
			const buf = Buffer.from(await response.arrayBuffer());
			return {
				buf,
				contentType: response.headers.get("content-type") || "",
				error: null,
				status: response.status,
				url,
			};
		} catch (error) {
			return {
				buf: Buffer.alloc(0),
				contentType: "",
				error: error.message,
				status: null,
				url,
			};
		}
	};

	if (!healthOk) {
		addCheck(
			"health",
			false,
			true,
			`GET / did not answer 200 within ${args.timeout} ms (last status=${lastStatus ?? "none"}, last error=${lastHealthError})${exitInfo ? `; server exited code=${exitInfo.code} signal=${exitInfo.signal}` : ""}`,
		);
	} else {
		addCheck(
			"health",
			true,
			true,
			isHeadless
				? `server is listening on 127.0.0.1:${port} after ${Date.now() - startedAt} ms (headless: no workbench GET / check)`
				: `GET / answered 200 after ${Date.now() - startedAt} ms`,
		);
	}

	if (healthOk && !isHeadless) {
		// Root HTML and every same-origin asset it references.
		const root = await httpGet("/");
		const html = root.buf.toString("utf8");
		const markers = {
			noUnresolvedTemplate: !/\{\{WORKBENCH_[A-Z0-9_]+\}\}/.test(html),
			webBaseURL: html.includes("vscode-workbench-web-base-url"),
			webConfiguration: html.includes(
				"vscode-workbench-web-configuration",
			),
			workbenchCSS: html.includes("workbench.css"),
			workbenchJs: html.includes("workbench.js"),
		};
		const refs = extractAssetRefs(html, root.url);
		const refResults = [];
		for (const ref of refs) {
			const asset = await httpGet(ref.url);
			refResults.push({
				bytes: asset.buf.length,
				contentType: asset.contentType,
				error: asset.error,
				ok: asset.status === 200,
				status: asset.status,
				url: ref.url,
			});
		}
		const staticRefs = refResults.filter((r) =>
			new URL(r.url).pathname.includes("/static/"),
		);
		const missingRefs = refResults.filter((r) => !r.ok);
		addCheck(
			"root-html",
			root.status === 200 &&
				root.contentType.toLowerCase().includes("text/html") &&
				Object.values(markers).every(Boolean) &&
				staticRefs.length > 0 &&
				missingRefs.length === 0 &&
				refResults.length >= 3,
			true,
			[
				`GET / -> HTTP ${root.status ?? "ERR"}${root.error ? ` (${root.error})` : ""}`,
				`content-type=${root.contentType || "none"}`,
				`markers=${Object.entries(markers)
					.map(([k, v]) => `${k}:${v ? "ok" : "MISSING"}`)
					.join(",")}`,
				`static refs=${staticRefs.length}/${refResults.length}`,
				missingRefs.length
					? `failed refs=${missingRefs.map((r) => `${new URL(r.url).pathname}(${r.status ?? r.error})`).join(",")}`
					: "all referenced assets 200",
			].join("; "),
		);
		result.root = {
			assetRefs: refResults,
			baseURL:
				(html.match(
					/id="vscode-workbench-web-base-url"[^>]*data-settings="([^"]*)"/,
				) || [])[1] ?? null,
			bytes: root.buf.length,
			contentType: root.contentType,
			markers,
			referencesStatic: staticRefs.length > 0,
			status: root.status,
		};

		// The authored serve.js appended `--enable-smoke-test-driver` from the
		// inherited Smoke=1; webClientServer reflects that in developmentOptions
		// (HTML attribute encoded). Without it the browser workbench never
		// registers window.driver for upstream PlaywrightDriver.
		const smokeDriverOk =
			/enableSmokeTestDriver(?:&quot;|")\s*:\s*true/.test(html);
		addCheck(
			"smoke-test-driver",
			smokeDriverOk,
			true,
			smokeDriverOk
				? "served workbench configuration has developmentOptions.enableSmokeTestDriver=true (Smoke=1 -> serve.js --enable-smoke-test-driver)"
				: "served workbench configuration lacks enableSmokeTestDriver=true; Smoke=1 did not reach out/server-main.js through serve.js",
		);

		// Core workbench JS/CSS.
		const wbJs = await httpGet(
			"/static/out/vs/code/browser/workbench/workbench.js",
		);
		addCheck(
			"workbench-js",
			wbJs.status === 200 && wbJs.buf.length > 10_000,
			true,
			`GET /static/out/vs/code/browser/workbench/workbench.js -> HTTP ${wbJs.status ?? "ERR"}, ${wbJs.buf.length} bytes, content-type=${wbJs.contentType || "none"}`,
		);
		const wbCSS = await httpGet(
			"/static/out/vs/code/browser/workbench/workbench.css",
		);
		addCheck(
			"workbench-css",
			wbCSS.status === 200 &&
				wbCSS.contentType.toLowerCase().includes("text/css") &&
				wbCSS.buf.length > 10_000,
			true,
			`GET /static/out/vs/code/browser/workbench/workbench.css -> HTTP ${wbCSS.status ?? "ERR"}, ${wbCSS.buf.length} bytes, content-type=${wbCSS.contentType || "none"}`,
		);

		// Codicon font: HTTP 200, font MIME, TrueType magic, plausible size.
		const ttf = await httpGet(
			"/static/out/vs/base/browser/ui/codicons/codicon/codicon.ttf",
		);
		const ttfMagicOk = hasMagic(ttf.buf, [
			"00010000",
			"74727565",
			"4f54544f",
			"74746366",
		]);
		const ttfTypeOk = /font\/(ttf|sfnt)/i.test(ttf.contentType);
		addCheck(
			"codicon-ttf",
			ttf.status === 200 &&
				ttfTypeOk &&
				ttfMagicOk &&
				ttf.buf.length > 10_000,
			true,
			`GET .../codicons/codicon/codicon.ttf -> HTTP ${ttf.status ?? "ERR"}, content-type=${ttf.contentType || "none"}, magic=${ttf.buf.subarray(0, 4).toString("hex") || "none"}, ${ttf.buf.length} bytes`,
			{
				bytes: ttf.buf.length,
				contentType: ttf.contentType,
				magic: ttf.buf.subarray(0, 4).toString("hex"),
				status: ttf.status,
			},
		);

		// codiconStyles.js (or the codicon.css equivalent).
		const styles = await httpGet(
			"/static/out/vs/base/browser/ui/codicons/codiconStyles.js",
		);
		let stylePath =
			"/static/out/vs/base/browser/ui/codicons/codiconStyles.js";
		let styleRes = styles;
		let styleOk =
			styles.status === 200 &&
			styles.buf.toString("utf8").includes("codicon");
		if (!styleOk) {
			stylePath =
				"/static/out/vs/base/browser/ui/codicons/codicon/codicon.css";
			styleRes = await httpGet(stylePath);
			styleOk =
				styleRes.status === 200 &&
				styleRes.buf.toString("utf8").includes("codicon") &&
				styleRes.buf.toString("utf8").includes("@font-face");
		}
		addCheck(
			"codicon-styles",
			styleOk,
			true,
			`GET ${stylePath} -> HTTP ${styleRes.status ?? "ERR"}, content-type=${styleRes.contentType || "none"}, ${styleRes.buf.length} bytes`,
		);

		// Builtin extension manifest (app/extensions.manifest.json).
		const manifest = await httpGet("/static/extensions.manifest.json");
		let manifestInfo = null;
		let manifestOk = false;
		if (manifest.status === 200) {
			try {
				const parsed = JSON.parse(manifest.buf.toString("utf8"));
				const list = Array.isArray(parsed.extensions)
					? parsed.extensions
					: [];
				const builtinCount = list.filter(
					(e) => e && e.builtin === true,
				).length;
				manifestInfo = {
					builtinCount,
					count: parsed.count ?? null,
					entries: list.length,
					sample: list
						.slice(0, 3)
						.map((e) => e.id ?? e.manifest?.publisher),
				};
				manifestOk = list.length > 0 && builtinCount > 0;
			} catch (error) {
				manifestInfo = { parseError: error.message };
			}
		}
		addCheck(
			"extension-manifest",
			manifestOk,
			true,
			`GET /static/extensions.manifest.json -> HTTP ${manifest.status ?? "ERR"}${manifestInfo ? `, ${JSON.stringify(manifestInfo)}` : ""}`,
		);

		// Builtin extension assets under /static/extensions/... .
		const setiPkg = await httpGet(
			"/static/extensions/theme-seti/package.json",
		);
		let setiPkgOk = false;
		let setiName = null;
		if (setiPkg.status === 200) {
			try {
				setiName =
					JSON.parse(setiPkg.buf.toString("utf8")).name ?? null;
				setiPkgOk = setiName === "theme-seti";
			} catch {
				/* handled below */
			}
		}
		addCheck(
			"theme-seti-manifest",
			setiPkgOk,
			true,
			`GET /static/extensions/theme-seti/package.json -> HTTP ${setiPkg.status ?? "ERR"}, name=${setiName ?? "unreadable"}`,
		);

		const setiWoff = await httpGet(
			"/static/extensions/theme-seti/icons/seti.woff",
		);
		addCheck(
			"theme-seti-font",
			setiWoff.status === 200 &&
				hasMagic(setiWoff.buf, ["774f4646"]) &&
				setiWoff.buf.length > 1000,
			true,
			`GET /static/extensions/theme-seti/icons/seti.woff -> HTTP ${setiWoff.status ?? "ERR"}, content-type=${setiWoff.contentType || "none"}, magic=${setiWoff.buf.subarray(0, 4).toString("hex") || "none"}, ${setiWoff.buf.length} bytes`,
		);

		const setiTheme = await httpGet(
			"/static/extensions/theme-seti/icons/vs-seti-icon-theme.json",
		);
		let setiThemeOk = false;
		let iconDefs = null;
		if (setiTheme.status === 200) {
			try {
				const parsed = JSON.parse(setiTheme.buf.toString("utf8"));
				iconDefs = parsed.iconDefinitions
					? Object.keys(parsed.iconDefinitions).length
					: 0;
				setiThemeOk = iconDefs > 0;
			} catch {
				/* handled below */
			}
		}
		addCheck(
			"theme-seti-icon-theme",
			setiThemeOk,
			true,
			`GET /static/extensions/theme-seti/icons/vs-seti-icon-theme.json -> HTTP ${setiTheme.status ?? "ERR"}, iconDefinitions=${iconDefs ?? "unreadable"}`,
		);

		// product.json (app/product.json).
		const product = await httpGet("/static/product.json");
		let productInfo = null;
		let productOk = false;
		if (product.status === 200) {
			try {
				const parsed = JSON.parse(product.buf.toString("utf8"));
				productInfo = {
					commit: parsed.commit ?? null,
					nameLong: parsed.nameLong ?? null,
					nameShort: parsed.nameShort ?? null,
					quality: parsed.quality ?? null,
					serverApplicationName: parsed.serverApplicationName ?? null,
					version: parsed.version ?? null,
				};
				productOk = Boolean(
					productInfo.nameShort &&
					productInfo.nameLong &&
					productInfo.serverApplicationName,
				);
			} catch (error) {
				productInfo = { parseError: error.message };
			}
		}
		addCheck(
			"product-json",
			productOk,
			true,
			`GET /static/product.json -> HTTP ${product.status ?? "ERR"}${productInfo ? `, ${JSON.stringify(productInfo)}` : ""}`,
		);

		// CEL accessor marker in the served workbench bootstrap. The built marker
		// is CEL_ExposeAccessor (with an underscore), not CELExposeAccessor.
		const exposeCandidates = [
			"/static/out/vs/workbench/browser/web.main.js",
			"/static/out/vs/workbench/browser/web.factory.js",
		];
		let exposeFile = null;
		let exposeStatus = null;
		let exposeBytes = 0;
		for (const candidate of exposeCandidates) {
			const res = await httpGet(candidate);
			if (
				res.status === 200 &&
				res.buf.toString("utf8").includes("CEL_ExposeAccessor")
			) {
				exposeFile = candidate;
				exposeStatus = res.status;
				exposeBytes = res.buf.length;
				break;
			}
			if (exposeStatus === null) {
				exposeStatus = res.status;
				exposeBytes = res.buf.length;
			}
		}
		addCheck(
			"js-cel-expose-accessor",
			Boolean(exposeFile),
			true,
			exposeFile
				? `GET ${exposeFile} -> HTTP ${exposeStatus}, contains CEL_ExposeAccessor (${exposeBytes} bytes)`
				: `CEL_ExposeAccessor not found in served ${exposeCandidates.join(" or ")} (first status=${exposeStatus ?? "ERR"})`,
		);

		// Builtin extension scanner markers in served workbench JS.
		const scannerPath =
			"/static/out/vs/workbench/services/extensionManagement/browser/builtinExtensionsScannerService.js";
		const scanner = await httpGet(scannerPath);
		const scannerText = scanner.buf.toString("utf8");
		const scannerMarkers = {
			IBuiltinExtensionsScannerService: scannerText.includes(
				"IBuiltinExtensionsScannerService",
			),
			builtinExtensionsPath: scannerText.includes(
				"builtinExtensionsPath",
			),
		};
		const extScannerPath =
			"/static/out/vs/workbench/services/extensions/browser/extensionsScannerService.js";
		const extScanner = await httpGet(extScannerPath);
		const extScannerMarkers = {
			AbstractExtensionsScannerService: extScanner.buf
				.toString("utf8")
				.includes("AbstractExtensionsScannerService"),
		};
		addCheck(
			"js-builtin-scanner",
			scanner.status === 200 &&
				extScanner.status === 200 &&
				Object.values(scannerMarkers).every(Boolean) &&
				Object.values(extScannerMarkers).every(Boolean),
			true,
			`${scannerPath} -> HTTP ${scanner.status ?? "ERR"} ${JSON.stringify(scannerMarkers)}; ${extScannerPath} -> HTTP ${extScanner.status ?? "ERR"} ${JSON.stringify(extScannerMarkers)}`,
		);

		// Negative: by design only /static/* is served; /out/* and /serve.js are 404.
		for (const negativePath of [
			"/out/vs/code/browser/workbench/workbench.js",
			"/serve.js",
		]) {
			const negative = await httpGet(negativePath);
			addCheck(
				`negative-${negativePath}`,
				negative.status === 404,
				false,
				`GET ${negativePath} -> HTTP ${negative.status ?? "ERR"} (expected 404 by design)`,
			);
		}

		// WebSocket upgrade: the server accepts the handshake without a
		// connection token. A non-101 status means the HTTP workbench may load
		// while the remote extension-host connection cannot be established.
		const upgrade = await probeWebSocketUpgrade(port);
		result.websocket = {
			status: upgrade.status,
			statusLine: upgrade.statusLine,
		};
		addCheck(
			"websocket-upgrade",
			upgrade.status === 101,
			true,
			`GET / with Upgrade: websocket -> ${upgrade.statusLine || "no response"}${upgrade.status === 101 ? " (handshake accepted)" : " (expected 101 Switching Protocols)"}`,
		);
	} else if (healthOk && isHeadless) {
		// Headless: no workbench page by design; probe the WebSocket upgrade
		// directly. Creating the agent server on that upgrade logs the
		// extension-host marker, so wait briefly for it here.
		const upgrade = await probeWebSocketUpgrade(port);
		result.websocket = {
			status: upgrade.status,
			statusLine: upgrade.statusLine,
		};
		addCheck(
			"websocket-upgrade",
			upgrade.status === 101,
			true,
			`GET / with Upgrade: websocket -> ${upgrade.statusLine || "no response"}${upgrade.status === 101 ? " (handshake accepted)" : " (expected 101 Switching Protocols)"}`,
		);
		const markerDeadline = Date.now() + Math.min(args.timeout, 15_000);
		while (
			!logText.includes("Extension host agent started") &&
			Date.now() < markerDeadline &&
			!exitInfo
		) {
			await sleep(200);
		}
	} else {
		if (!isHeadless)
			addCheck(
				"root-html",
				false,
				true,
				"skipped: server did not become healthy",
			);
		addCheck(
			"websocket-upgrade",
			false,
			true,
			isHeadless
				? "skipped: server did not start listening"
				: "skipped: server did not become healthy",
		);
	}

	// ---- extension host log marker ---------------------------------------------
	markerSeen = logText.includes("Extension host agent started");
	addCheck(
		"extension-host-log",
		markerSeen,
		true,
		markerSeen
			? 'server log contains "Extension host agent started"'
			: `server log does not contain "Extension host agent started"${exitInfo ? ` (exit code=${exitInfo.code} signal=${exitInfo.signal})` : ""}`,
	);

	// Upstream test/automation/src/playwrightBrowser.ts waits for this exact
	// stdout line (`Web UI available at (.+)`) before launching the browser.
	// Upstream remoteExtensionHostAgentServer.ts prints it only when
	// `out/vs/code/browser/workbench/workbench.html` exists.
	if (!isHeadless) {
		const webUiSeen = /Web UI available at https?:\/\//.test(logText);
		addCheck(
			"web-ui-endpoint",
			webUiSeen,
			true,
			webUiSeen
				? 'server log contains "Web UI available at <url>" (upstream playwrightBrowser.ts waitForEndpoint)'
				: 'server log lacks "Web UI available at <url>"; playwrightBrowser.ts waitForEndpoint would time out (missing workbench.html or non-server entry)',
		);
	}

	result.server = {
		...(result.server ?? {}),
		exit: exitInfo,
		extensionHostStarted: markerSeen,
		logTail: ((text, max = 4000) => {
			return text.length > max ? text.slice(-max) : text;
		})(logText, 8000),
	};

	// ---- stop server and confirm the port is closed -----------------------------
	await stopChild(child);
	let portClosed = false;
	const closeDeadline = Date.now() + 10_000;
	while (Date.now() < closeDeadline) {
		if (!(await isPortOpen(port))) {
			portClosed = true;
			break;
		}
		await sleep(200);
	}
	addCheck(
		"port-closed",
		portClosed,
		true,
		portClosed
			? `127.0.0.1:${port} no longer accepts connections after killing pid ${child.pid}`
			: `127.0.0.1:${port} is still accepting connections after killing pid ${child.pid}`,
	);

	result.server.finalExit = exitInfo;
	result.durationMs = Date.now() - startedAt;
	return finish(result, args, child, dataDir);
}

function waitForExit(child, timeoutMs) {
	return new Promise((resolve) => {
		if (child.exitCode !== null || child.signalCode !== null) {
			resolve(true);
			return;
		}
		let done = false;
		const finish = (exited) => {
			if (done) return;
			done = true;
			clearTimeout(timer);
			resolve(exited);
		};
		const timer = setTimeout(() => finish(false), timeoutMs);
		child.once("exit", () => finish(true));
	});
}

async function stopChild(child) {
	if (!child || child.exitCode !== null || child.signalCode !== null) return;
	try {
		if (process.platform === "win32") {
			// /T also takes the extension host child down; /F because the server
			// has no console to receive a Ctrl+C.
			spawnSync("taskkill", ["/PID", String(child.pid), "/T", "/F"], {
				stdio: "ignore",
				timeout: 10_000,
				windowsHide: true,
			});
		} else {
			child.kill("SIGTERM");
		}
	} catch {
		/* fall through to kill */
	}
	if (!(await waitForExit(child, 8000))) {
		try {
			child.kill("SIGKILL");
		} catch {
			/* ignore */
		}
		await waitForExit(child, 3000);
	}
}

async function finish(result, args, child, dataDir) {
	result.checks = result.checks ?? [];
	const requiredFailed = result.checks.filter((c) => c.required && !c.ok);
	const warnings = result.checks.filter((c) => !c.required && !c.ok);
	result.ok = requiredFailed.length === 0;
	result.summary = {
		checks: result.checks.length,
		failed: result.checks.filter((c) => !c.ok).map((c) => c.id),
		requiredFailed: requiredFailed.length,
		warnings: warnings.length,
	};

	if (dataDir && !args.keepDataDir) {
		try {
			await rm(dataDir, {
				force: true,
				maxRetries: 6,
				recursive: true,
				retryDelay: 250,
			});
		} catch (error) {
			result.warnings.push(
				`could not remove temp data dir ${dataDir}: ${error.message}`,
			);
		}
	}

	if (args.json) {
		process.stdout.write(`${JSON.stringify(result, null, 2)}\n`);
	} else {
		console.log(
			`Land server smoke — ${result.mode}${result.expected ? ` (${result.expected.profiles.join(" | ")})` : ""}`,
		);
		console.log(`Package: ${result.appDir}`);
		console.log(
			`URL: ${result.url ?? "(not started)"}   pid=${result.server?.pid ?? "-"}`,
		);
		for (const check of result.checks) {
			console.log(
				`[${check.ok ? "PASS" : check.required ? "FAIL" : "WARN"}] ${check.id} — ${check.detail}`,
			);
		}
		for (const warning of result.warnings) console.log(`[WARN] ${warning}`);
		console.log(
			`Result: ${result.ok ? "PASS" : "FAIL"} — ${result.summary.checks} checks, ${result.summary.requiredFailed} required failed, ${result.summary.warnings} warnings, ${result.durationMs} ms`,
		);
		if (!result.ok && result.server?.logTail) {
			console.log("--- server log tail ---");
			console.log(result.server.logTail);
		}
	}
	return result.ok ? 0 : 1;
}

main()
	.then((code) => {
		process.exitCode = code ?? 1;
	})
	.catch((error) => {
		console.error(`server-smoke: internal error: ${error?.stack ?? error}`);
		process.exitCode = 1;
	});
