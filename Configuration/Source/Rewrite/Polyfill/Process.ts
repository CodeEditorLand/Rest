/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/Process.ts: extended polyfill for Node's `process` in the renderer sandbox.
 *
 * @module ProcessPolyfill
 *
 * ## Contract
 *
 * - `getProcess() -> Promise<ProcessPolyfill>`: returns the singleton, creating it from Tauri-reported configuration (or `DEFAULT_PROCESS_CONFIG` when that fails) on first call.
 * - `getProcessSync() -> ProcessPolyfill`: returns the singleton, creating it from `DEFAULT_PROCESS_CONFIG` when none exists.
 * - `installProcessPolyfill() -> Promise<void>`: claims `__PROCESS_POLYFILL_INSTALLED__` after the async configuration succeeds and assigns `window.process` and `window.vscode.process`; a no-op without `window` or after a claim.
 * - `installProcessPolyfillSync()`: claims the guard and installs a default-configured instance synchronously.
 * - The instance exposes `argv` (empty), `browser` (`true`), `type` (`"renderer"`), `release`, `features`, `hrtime()`, `cwd()`, `cpuUsage()`, `getProcessMemoryInfo()`, `shellEnv()`, `umask()`, `exit()`, `kill()`, `nextTick()`, `setTitle()`/`getTitle()`, `on`/`once`/`removeListener`/`removeAllListeners`, and the getters `exitCode`, `exited`, `connected` (`true`).
 * - Refuses to exit: `exit(<Code>)` records the code, emits `exit`, closes `window` when present, then throws `Error("Process cannot exit in browser environment")` (mechanism: `throw`).
 * - `getProcessMemoryInfo()` calls the direct `process_get_memory_info` command and normalizes both Mountain shapes (`{ private, shared, residentSet }` bytes from the direct command, or the Electron `{ workingSetSize, peakWorkingSetSize, privateBytes, sharedBytes }` shape) into Electron's `ProcessMemoryInfo`; a failed Tauri call resolves with all-zero counters.
 * - `kill(<Pid>, <Signal>?)` routes to Mountain's `nativeHost:killProcess` with `[<Pid>]`; `<Signal>` is ignored because the host handler always force-kills.
 *
 * ## Limits
 *
 * - `cpuUsage` has no real CPU counter: `user` is the cumulative `performance.now()` in microseconds and `system` is always `0`.
 * - `umask` always returns `0o022`; `kill` returns `false` for a non-finite or non-positive pid, otherwise `true` once the Tauri call is dispatched and ignores its rejection.
 * - `getProcessMemoryInfo()` reports bytes from the direct command as reported by Mountain; Electron callers that expect kilobytes must scale them.
 * - `versions.node`, `versions.chrome` and `versions.electron` fall back to `"unknown"`; `chrome` is detected from `navigator.userAgent` when not provided.
 * - On import, the async installer falls back to `installProcessPolyfillSync()` and reports `polyfill.install` telemetry when it fails.
 * - Leaves `window.vscode.process` alone when Wind's `Install` already set it (the Electron route); on a route without Wind preload (the Server route) it installs `window.process` and `window.vscode.process`.
 */

import { Claim } from "./Claim.js";

import { Invoke as invokeTauri, TauriInvoke } from "./Tauri.js";

// ============================================================================
// Types
// ============================================================================

declare global {

	interface Window {
		__PROCESS_POLYFILL_INSTALLED__?: boolean;
	}
}

/** Process versions object: Node, Chrome and Electron strings. */
interface ProcessVersions {

	/** Node version. */
	node: string;

	/** Chrome (webview) version. */
	chrome: string;

	/** Electron version. */
	electron: string;

	/** V8 version. */
	v8?: string;

	/** libuv version. */
	uv?: string;

	/** zlib version. */
	zlib?: string;

	/** brotli version. */
	brotli?: string;

	/** c-ares version. */
	ares?: string;

	/** Node module ABI version. */
	modules?: string;

	/** nghttp2 version. */
	nghttp2?: string;

	/** N-API version. */
	napi?: string;

	/** OpenSSL version. */
	openssl?: string;
}

/** Process CPU usage snapshot. */
interface ProcessCPUUsage {

	/** User time in microseconds. */
	user: number;

	/** System time in microseconds; always `0` in this polyfill. */
	system: number;
}

/** Process memory info, as reported by `process_get_memory_info`. */
interface ProcessMemoryInfo {

	/** Working set size in bytes. */
	workingSetSize: number;

	/** Peak working set size in bytes. */
	peakWorkingSetSize: number;

	/** Private bytes. */
	privateBytes: number;

	/** Shared bytes. */
	sharedBytes: number;

	/** Resident set size in bytes. */
	residentSet: number;

	/** Heap total in bytes. */
	heapTotal?: number;

	/** Heap used in bytes. */
	heapUsed?: number;

	/** External memory in bytes. */
	external?: number;

	/** Array buffer memory in bytes. */
	arrayBuffers?: number;
}

/** Event names accepted by `on`, `once`, `removeListener` and `removeAllListeners`. */
type ProcessEventType =
	| "beforeExit"
	| "disconnect"
	| "exit"
	| "message"
	| "multipleResolves"
	| "rejectionHandled"
	| "uncaughtException"
	| "unhandledRejection"
	| "warning"
	| "worker";

/** Process event listener function. */
type ProcessEventListener = (...args: unknown[]) => void;

/** Configuration used to build one `ProcessPolyfill` instance. */
interface ProcessConfig {

	/** Application executable path. */
	execPath?: string;

	/** Node-style exec arguments. */
	execArgv?: string[];

	/** Environment variables. */
	env?: Record<string, string>;

	/** Platform identifier. */
	platform?: string;

	/** Architecture identifier. */
	arch?: string;

	/** Node, Chrome and Electron versions. */
	version?: ProcessVersions;

	/** Process id. */
	pid?: number;

	/** Parent process id. */
	ppid?: number;

	/** Process title. */
	title?: string;

	/** Working directory reported by `cwd()`. */
	cwd?: string;
}

// ============================================================================
// Process Configuration
// ============================================================================

/** Configuration used when no Tauri-reported configuration is available. */
const DEFAULT_PROCESS_CONFIG: ProcessConfig = {

	arch: "unknown",

	env: {
		NODE_ENV: "production",

		// Tells the Electron workbench to use relative imports
		// instead of vscode-file:// URLs (WKWebView can't import()
		// from custom schemes). Paired with _VSCODE_USE_RELATIVE_IMPORTS
		// set in Base.astro.
		VSCODE_DEV: "true",
	},

	execArgv: [],

	execPath: "",

	pid: 1,

	platform: "unknown",

	ppid: 0,
};

/**
 * Map a configuration `versions` record onto `ProcessVersions`; each of
 * `node`, `chrome` and `electron` defaults to `"unknown"` when absent or not a
 * string. Returns `undefined` when the record is absent.
 */
function versionsFromConfiguration(
	Raw: Record<string, unknown> | undefined,
): ProcessVersions | undefined {

	if (!Raw || typeof Raw !== "object") return undefined;

	const Node = typeof Raw["node"] === "string" ? Raw["node"] : "unknown";

	return {
		chrome: typeof Raw["chrome"] === "string" ? Raw["chrome"] : "unknown",

		electron:
			typeof Raw["electron"] === "string" ? Raw["electron"] : "unknown",

		node: Node,
	};
}

/**
 * Query Tauri for the process configuration; falls back to
 * `DEFAULT_PROCESS_CONFIG` when no Tauri invoke is available or a query throws.
 */
async function getProcessConfiguration(): Promise<ProcessConfig> {

	try {
		if (TauriInvoke() !== undefined) {
			// Try to get actual process info from Tauri
			const [execPath, platform, arch, pid, shellEnv, configuration] =
				await Promise.allSettled([
					invokeTauri<string>("process_get_exec_path", {}),

					invokeTauri<string>("process_get_platform", {}),

					invokeTauri<string>("process_get_arch", {}),

					invokeTauri<number>("process_get_pid", {}),

					invokeTauri<Record<string, string>>(
						"process_get_shell_env",

						{},
					),

					invokeTauri<Record<string, unknown>>(
						"MountainGetWorkbenchConfiguration",

						{},
					),
				]);

			const Configuration =
				configuration.status === "fulfilled"
					? configuration.value
					: undefined;

			const Versions = versionsFromConfiguration(
				Configuration?.["versions"] as
					Record<string, unknown> | undefined,
			);

			const Cwd =
				typeof Configuration?.["VSCODE_CWD"] === "string"
					? (Configuration["VSCODE_CWD"] as string)

					: typeof Configuration?.["appRoot"] === "string"
						? (Configuration["appRoot"] as string)

						: undefined;

			const RawUserEnv = Configuration?.["userEnv"];

			const UserEnv =
				RawUserEnv && typeof RawUserEnv === "object"
					? (RawUserEnv as Record<string, string>)

					: {};

			return {
				...DEFAULT_PROCESS_CONFIG,
				...(shellEnv.status === "fulfilled" ||
				Object.keys(UserEnv).length > 0
					? {
							env: {
								...DEFAULT_PROCESS_CONFIG.env,
								...UserEnv,
								...(shellEnv.status === "fulfilled"
									? shellEnv.value
									: {}),
							},
						}
					: {}),
				...(Versions && { version: Versions }),
				...(Cwd && { cwd: Cwd }),
				...(execPath.status === "fulfilled" && {
					execPath: execPath.value,
				}),
				...(platform.status === "fulfilled" && {
					platform: platform.value,
				}),
				...(arch.status === "fulfilled" && { arch: arch.value }),
				...(pid.status === "fulfilled" && { pid: pid.value }),
			};
		}
	} catch (error) {}

	return DEFAULT_PROCESS_CONFIG;
}

/**
 * Normalize either Mountain memory shape into Electron's `ProcessMemoryInfo`.
 *
 * The direct `process_get_memory_info` command returns `{ private, shared,
 * residentSet }` bytes; the Mountain `process:getMemoryInfo` wire returns the
 * Electron shape (`workingSetSize`, `peakWorkingSetSize`, `privateBytes`,
 * `sharedBytes`). Unknown or missing counters become `0`.
 */
function NormalizeMemoryInfo(Raw: unknown): ProcessMemoryInfo {

	const Obj =
		Raw !== null && typeof Raw === "object"
			? (Raw as Record<string, unknown>)

			: {};

	const NumberOf = (Key: string): number =>
		typeof Obj[Key] === "number" && Number.isFinite(Obj[Key] as number)

			? (Obj[Key] as number)

			: 0;

	const Resident =
		"residentSet" in Obj
			? NumberOf("residentSet")

			: NumberOf("workingSetSize");

	const Result: ProcessMemoryInfo = {
		peakWorkingSetSize:
			"peakWorkingSetSize" in Obj
				? NumberOf("peakWorkingSetSize")

				: Resident,

		privateBytes:
			"privateBytes" in Obj
				? NumberOf("privateBytes")

				: NumberOf("private"),

		residentSet: Resident,

		sharedBytes:
			"sharedBytes" in Obj
				? NumberOf("sharedBytes")

				: NumberOf("shared"),

		workingSetSize:
			"workingSetSize" in Obj
				? NumberOf("workingSetSize")

				: Resident,
	};

	for (const Key of ["heapTotal", "heapUsed", "external", "arrayBuffers"]) {
		if (typeof Obj[Key] === "number") {
			(Result as unknown as Record<string, unknown>)[Key] = Obj[Key];
		}
	}

	return Result;
}

// ============================================================================
// Version Detection
// ============================================================================

/** Detect the Chrome version from `navigator.userAgent`, or `"0.0.0.0"`. */
function detectChromeVersion(): string {

	return (
		navigator.userAgent.match(/Chrome\/(\d+\.\d+\.\d+\.\d+)/)?.[1] ??
		"0.0.0.0"
	);
}

/** Build a versions object, detecting `chrome` from the user agent when missing or `"unknown"`. */
function createVersions(Provided?: ProcessVersions): ProcessVersions {

	if (Provided) {
		return {
			...Provided,

			chrome:
				Provided.chrome && Provided.chrome !== "unknown"
					? Provided.chrome
					: detectChromeVersion(),
		};
	}

	return {
		chrome: detectChromeVersion(),

		electron: "unknown",

		node: "unknown",
	};
}

// ============================================================================
// HRTime Implementation
// ============================================================================

/**
 * Get high-resolution time in `[seconds, nanoseconds]` from `performance.now()`.
 */
function hrtime(time?: [number, number]): [number, number] {

	// Convert to nanoseconds
	const now = performance.now() * 1e6;

	const seconds = Math.floor(now / 1e9);

	const nanoseconds = Math.floor(now % 1e9);

	if (time) {
		const diff = now - (time[0] * 1e9 + time[1]);

		return [Math.floor(diff / 1e9), Math.floor(diff % 1e9)];
	}

	return [seconds, nanoseconds];
}

// ============================================================================
// CPU Usage Tracking
// ============================================================================

/** Last CPU usage snapshot for diff calculation. */
let lastCPUUsage: ProcessCPUUsage | null = null;

/**
 * Get process CPU usage. The browser exposes no per-process CPU counter, so
 * the cumulative wall clock (in microseconds) stands in for user time and
 * system time stays zero; the value is monotonic and diffable like Node's.
 */
function cpuUsage(previousValue?: ProcessCPUUsage): ProcessCPUUsage {

	const User = Math.floor(performance.now() * 1000);

	if (previousValue && lastCPUUsage) {
		const Current = { system: 0, user: User };

		lastCPUUsage = Current;

		return {
			system: 0,

			user: Math.max(0, Current.user - previousValue.user),
		};
	}

	lastCPUUsage = { system: 0, user: User };

	return { system: 0, user: User };
}

// ============================================================================
// Process Class
// ============================================================================

/**
 * ProcessPolyfill class implementing Node.js process object
 */
class ProcessPolyfill {

	/** Platform identifier. */
	public readonly platform: string;

	/** Architecture identifier. */
	public readonly arch: string;

	/** Node version string, `v<versions.node>` or `v0.0.0`. */
	public readonly version: string;

	/** Node, Chrome and Electron versions. */
	public readonly versions: ProcessVersions;

	/** Process id. */
	public readonly pid: number;

	/** Parent process id. */
	public readonly ppid: number;

	/** Application executable path. */
	public execPath: string;

	/** Node-style exec arguments. */
	public execArgv: string[];

	/** Environment variables. */
	public env: Record<string, string>;

	/** Process title. */
	public title: string;

	/** Event listeners by event name. */
	private listeners: Map<ProcessEventType, Set<ProcessEventListener>> =
		new Map();

	/** Exit code recorded by `exit()`, or `null`. */
	private _exitCode: number | null = null;

	/** Whether `exit()` was called. */
	private _exited: boolean = false;

	/** Working directory from configuration, or `null`. */
	private cwdPath: string | null = null;

	constructor(config: ProcessConfig) {
		// Initialize core properties
		this.platform =
			config.platform ?? DEFAULT_PROCESS_CONFIG.platform ?? "unknown";

		this.arch = config.arch ?? DEFAULT_PROCESS_CONFIG.arch ?? "unknown";

		this.versions = createVersions(config.version);

		this.version =
			this.versions.node !== "unknown"
				? `v${this.versions.node}`
				: "v0.0.0";

		this.cwdPath = config.cwd ?? null;

		this.pid = config.pid ?? DEFAULT_PROCESS_CONFIG.pid ?? 1;

		this.ppid = config.ppid ?? DEFAULT_PROCESS_CONFIG.ppid ?? 0;

		this.execPath =
			config.execPath ?? DEFAULT_PROCESS_CONFIG.execPath ?? "";

		this.execArgv =
			config.execArgv ?? DEFAULT_PROCESS_CONFIG.execArgv ?? [];

		this.env = config.env ?? DEFAULT_PROCESS_CONFIG.env ?? {};

		this.title = "codeeditorland";

		// Add additional process properties
		this.setUpProcessProperties();
	}

	/**
	 * Define the non-configurable Node compatibility properties (`argv`,
	 * `browser`, `type`, `release`, `features`) and assign `hrtime`.
	 */
	private setUpProcessProperties(): void {
		// Process arguments (empty in renderer process)
		Object.defineProperty(this, "argv", {
			configurable: false,
			enumerable: true,
			value: [],
			writable: false,
		});

		// Browser property for Node.js compatibility
		Object.defineProperty(this, "browser", {
			configurable: false,
			enumerable: true,
			value: true,
			writable: false,
		});

		// Type of process
		Object.defineProperty(this, "type", {
			configurable: false,
			enumerable: true,
			value: "renderer",
			writable: false,
		});

		// Release information
		Object.defineProperty(this, "release", {
			configurable: false,
			enumerable: true,
			value: {
				headersUrl:
					"https://nodejs.org/download/release/v20.11.0/node-v20.11.0-headers.tar.gz",
				libUrl: "https://nodejs.org/download/release/v20.11.0/node-v20.11.0-darwin-arm64.tar.gz",
				name: "node",
				sourceUrl:
					"https://nodejs.org/download/release/v20.11.0/node-v20.11.0.tar.gz",
			},
			writable: false,
		});

		// Features
		Object.defineProperty(this, "features", {
			configurable: false,
			enumerable: true,
			value: {
				debug: false,
				inspector: true,
				ipv6: true,
				tls: true,
				tls_alpn: true,
				tls_ocsp: true,
				tls_sni: true,
				uv: true,
			},
			writable: false,
		});

		// Set up hrtime function
		this.hrtime = hrtime;
	}

	// ============================================================================
	// Methods
	// ============================================================================

	/**
	 * Get current working directory: the configured path, else `env.PWD`, else `/`.
	 */
	cwd(): string {
		return this.cwdPath ?? this.env["PWD"] ?? "/";
	}

	/**
	 * High-resolution timer, in `[seconds, nanoseconds]`.
	 */
	hrtime: (time?: [number, number]) => [number, number] = hrtime;

	/**
	 * Ask the host for process memory info (Electron-specific); resolves with
	 * all-zero counters when the Tauri call fails.
	 */
	getProcessMemoryInfo(): Promise<ProcessMemoryInfo> {
		return invokeTauri<Record<string, unknown>>(
			"process_get_memory_info",

			{},
		)
			.then((Raw) => NormalizeMemoryInfo(Raw))
			.catch(() => {
				// The host could not report memory; report zeros rather than
				// inventing a footprint.
				return NormalizeMemoryInfo(undefined);
			});
	}

	/**
	 * Get CPU usage; with `<previousValue>`, returns the delta against it.
	 */
	cpuUsage(previousValue?: ProcessCPUUsage): ProcessCPUUsage {
		return cpuUsage(previousValue);
	}

	/**
	 * Get the shell environment from the host, falling back to `this.env`.
	 */
	async shellEnv(): Promise<Record<string, string>> {
		try {
			return await invokeTauri<Record<string, string>>(
				"process_get_shell_env",

				{},
			);
		} catch {
			return this.env;
		}
	}

	/**
	 * Umask: always returns `0o022`; `<mask>` is ignored.
	 */
	umask(_mask?: number): number {
		return 0o022;
	}

	/**
	 * Record `<code>`, emit `exit`, close `window` when present, then throw
	 * `Error("Process cannot exit in browser environment")`.
	 */
	exit(code?: number): never {
		this._exitCode = code ?? 0;

		this._exited = true;

		// Emit 'exit' event
		this.emit("exit", this._exitCode);

		// In browser, we can't actually exit, so we reload or close
		if (typeof window !== "undefined") {
			window.close();
		}

		throw new Error(`Process cannot exit in browser environment`);
	}

	/**
	 * Ask the host to kill `<pid>`; returns `true` once the Tauri call is
	 * dispatched, `false` when dispatch throws. The rejection is ignored.
	 */
	kill(pid: number, signal?: string | number): boolean {
		try {
			if (!Number.isFinite(pid) || pid <= 0) return false;

			// Mountain's real process-kill handler. It takes the PID as the
			// first positional argument and always force-kills; `signal` has no
			// host equivalent.
			invokeTauri("nativeHost:killProcess", [pid]).catch(() => {
				// Ignore errors
			});

			return true;
		} catch {
			return false;
		}
	}

	/**
	 * Next tick - schedules callback to run in next event loop iteration
	 */
	nextTick(callback: (...args: unknown[]) => void, ...args: unknown[]): void {
		if (typeof queueMicrotask === "function") {
			queueMicrotask(() => callback(...args));
		} else {
			Promise.resolve().then(() => callback(...args));
		}
	}

	/**
	 * Set process title
	 */
	setTitle(title: string): void {
		this.title = title;

		// In browser, we can update document.title
		if (typeof document !== "undefined") {
			document.title = title;
		}
	}

	/**
	 * Get process title
	 */
	getTitle(): string {
		return this.title;
	}

	// ============================================================================
	// Event Methods
	// ============================================================================

	/**
	 * Add event listener
	 */
	on(event: ProcessEventType, listener: ProcessEventListener): this {
		if (!this.listeners.has(event)) {
			this.listeners.set(event, new Set());
		}

		this.listeners.get(event)!.add(listener);

		return this;
	}

	/**
	 * Add one-time event listener
	 */
	once(event: ProcessEventType, listener: ProcessEventListener): this {
		const wrappedListener: ProcessEventListener = (...args) => {
			this.removeListener(event, wrappedListener);

			listener(...args);
		};

		return this.on(event, wrappedListener);
	}

	/**
	 * Remove event listener
	 */
	removeListener(
		event: ProcessEventType,

		listener: ProcessEventListener,
	): this {
		const listeners = this.listeners.get(event);

		if (listeners) {
			listeners.delete(listener);

			if (listeners.size === 0) {
				this.listeners.delete(event);
			}
		}

		return this;
	}

	/**
	 * Remove all listeners for an event
	 */
	removeAllListeners(event?: ProcessEventType): this {
		if (event) {
			this.listeners.delete(event);
		} else {
			this.listeners.clear();
		}

		return this;
	}

	/**
	 * Emit event to all listeners; returns `false` when none are registered.
	 * A throwing listener is swallowed.
	 */
	private emit(event: ProcessEventType, ...args: unknown[]): boolean {
		const listeners = this.listeners.get(event);

		if (!listeners || listeners.size === 0) {
			return false;
		}

		listeners.forEach((listener) => {
			try {
				listener(...args);
			} catch (error) {}
		});

		return true;
	}

	// ============================================================================
	// Getters
	// ============================================================================

	/** Exit code recorded by `exit()`, or `null`. */
	get exitCode(): number | null {
		return this._exitCode;
	}

	/** Whether `exit()` was called. */
	get exited(): boolean {
		return this._exited;
	}

	/** Always `true`: the renderer process is considered connected. */
	get connected(): boolean {
		// In browser renderer process, always "connected"
		return true;
	}
}

// ============================================================================
// Singleton Instance
// ============================================================================

/** The process singleton, created on first request. */
let processInstance: ProcessPolyfill | null = null;

/** Shared promise for the first configuration query. */
let processConfigPromise: Promise<ProcessConfig> | null = null;

/**
 * Get the process singleton, creating it from the Tauri-reported configuration
 * on first call.
 */
export async function getProcess(): Promise<ProcessPolyfill> {

	if (!processInstance) {
		if (!processConfigPromise) {
			processConfigPromise = getProcessConfiguration();
		}

		processInstance = new ProcessPolyfill(await processConfigPromise);
	}

	return processInstance;
}

/**
 * Get the process singleton synchronously, creating it from
 * `DEFAULT_PROCESS_CONFIG` when none exists yet.
 */
export function getProcessSync(): ProcessPolyfill {

	if (!processInstance) {
		processInstance = new ProcessPolyfill(DEFAULT_PROCESS_CONFIG);
	}

	return processInstance;
}

// ============================================================================
// Installation
// ============================================================================

/**
 * Install the process polyfill asynchronously: await the configuration, claim
 * the guard, then assign `window.process` and `window.vscode.process`.
 */
export async function installProcessPolyfill(): Promise<void> {

	if (typeof window === "undefined") {
		return;
	}

	// Prevent double installation
	if (window.__PROCESS_POLYFILL_INSTALLED__) {
		return;
	}

	// Wind's Install owns `window.vscode.process` on the Electron route.
	if (typeof window.vscode !== "undefined" && window.vscode.process) {
		return;
	}

	// Get process configuration and create instance
	const proc = await getProcess();

	// Claim only after the async path succeeded, so the sync fallback can
	// still install when `getProcess()` throws.
	if (!Claim("__PROCESS_POLYFILL_INSTALLED__")) {
		return;
	}

	// Attach to global window for VSCode
	try {
		// Make process available globally
		window.process = proc as unknown as typeof window.process;

		// Also attach to window.vscode if available
		if (typeof window.vscode !== "undefined") {
			window.vscode.process = proc;
		}
	} catch (error) {}
}

/**
 * Install the process polyfill synchronously from `DEFAULT_PROCESS_CONFIG`,
 * claiming the guard.
 */
export function installProcessPolyfillSync(): void {

	// Wind's Install owns `window.vscode.process` on the Electron route.
	if (
		typeof window !== "undefined" &&
		typeof window.vscode !== "undefined" &&
		window.vscode.process
	) {
		return;
	}

	if (!Claim("__PROCESS_POLYFILL_INSTALLED__")) {
		return;
	}

	const proc = getProcessSync();

	window.process = proc as unknown as typeof window.process;

	if (typeof window.vscode !== "undefined") {
		window.vscode.process = proc;
	}
}

// ============================================================================
// Exports
// ============================================================================

/** The process implementation class, exported for tests and embedding. */
export { ProcessPolyfill };

// Auto-install on import (async)
if (typeof window !== "undefined") {

	installProcessPolyfill().catch((Error: unknown) => {
		// Fallback to sync installation. The async path is preferred
		// (it queries Tauri for env / cwd / argv); the sync path uses
		// window-level defaults. Report the async failure so we can
		// see when the env-bridge degrades silently.
		globalThis.__LAND_POLYFILL_TELEMETRY__?.On(
			"polyfill.install",

			Error,

			{ Phase: "async-fallback-to-sync", Polyfill: "ProcessPolyfill" },
		);

		installProcessPolyfillSync();
	});
}
